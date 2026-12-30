//! The text field of the editor. What it holds, what its keys mean and how it looks come from
//! `proto-ui-04/src/text-field.proto.ts`; the caret, the selection, the clipboard, the undo history
//! and the input method come from the text control of the compiler. This file hands the signals
//! to the editor and steps numbers.

use std::{cell::RefCell, ops::Range, rc::Rc};

use gpui::{
    App, AppContext, Context, Entity, EventEmitter, IntoElement, KeyDownEvent, Render, RenderOnce,
    SharedString, Subscription, Window, div, prelude::*,
};
use proto_ui_gpui_support::{ActionOutcome, text_control::TextControlColors};
use verdant_text_field::{VerdantTextField, VerdantTextFieldProps, VerdantTextFieldSignal};

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Event {
    Changed { value: String, composing: bool },
    Replaced { value: String },
    CompositionEnd { value: String },
    Submit { value: String },
    Cancel,
    Advance { value: String, forward: bool },
    Blur { value: String },
    Navigation { key: String, value: String, shift: bool, command: bool },
    Failure(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Options {
    pub auto_focus: bool,
    pub select_all: bool,
    pub submit_on_enter: bool,
    pub cancel_on_escape: bool,
    pub advance_on_tab: bool,
    pub commit_on_blur: bool,
    pub search_navigation: bool,
    pub inline: bool,
    pub numeric: Option<Numeric>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Numeric {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub default: f64,
}

impl Numeric {
    fn stepped(&self, value: &str, up: bool) -> String {
        let base = value.trim().parse::<f64>().unwrap_or(self.default);
        let next = (base + if up { self.step } else { -self.step }).clamp(self.min, self.max);
        if next.fract().abs() < 1e-9 { format!("{}", next.round() as i64) } else { format!("{next:.2}") }
    }
}

type Callback = Rc<dyn Fn(Event, &mut Window, &mut App)>;

pub(crate) struct Field {
    options: Options,
    callback: Option<Callback>,
    proto: Entity<VerdantTextField>,
    _signals: Subscription,
    _state: Subscription,
}

impl EventEmitter<Event> for Field {}

fn single_line(text: &str) -> String {
    text.replace(['\r', '\n'], "")
}

impl Field {
    pub fn new(label: &str, value: &str, window: &mut Window, cx: &mut App) -> Entity<Self> {
        Self::with_options(label, value, Options::default(), window, cx)
    }

    pub fn with_options(label: &str, value: &str, options: Options, window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::create(label, value, options, window, cx))
    }

    fn create(label: &str, value: &str, options: Options, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let props = VerdantTextFieldProps {
            label: label.to_owned(),
            initialValue: single_line(value),
            plain: options.inline,
            submitOnEnter: options.submit_on_enter,
            cancelOnEscape: options.cancel_on_escape,
            advanceOnTab: options.advance_on_tab,
            commitOnBlur: options.commit_on_blur,
            searchNavigation: options.search_navigation,
            hasNumeric: options.numeric.is_some(),
        };
        let proto = cx.new(|cx| {
            VerdantTextField::new(props, super::adw::resolve, cx).with_style_projection(|_, style| {
                style.flex_grow = Some(1.);
                style.min_size.width = Some(gpui::px(0.).into());
            })
        });
        let signals = cx.subscribe_in(&proto, window, Self::signal);
        let state = cx.observe(&proto, |_, _, cx| cx.notify());
        if options.auto_focus {
            let proto = proto.downgrade();
            window.defer(cx, move |window, cx| {
                let _ = proto.update(cx, |proto, cx| proto.actions(cx).focusSelf(window));
            });
        }
        let field = Self { options, callback: None, proto, _signals: signals, _state: state };
        if field.options.select_all { field.select_all(cx); }
        field
    }

    fn signal(&mut self, _: &Entity<VerdantTextField>, signal: &VerdantTextFieldSignal, window: &mut Window, cx: &mut Context<Self>) {
        use VerdantTextFieldSignal as Signal;
        let event = match signal {
            Signal::changed(e) => Event::Changed { value: e.value.clone(), composing: e.composing },
            Signal::compositionEnded(e) => Event::CompositionEnd { value: e.value.clone() },
            Signal::submitted(e) => Event::Submit { value: e.value.clone() },
            Signal::canceled(_) => Event::Cancel,
            Signal::advanced(e) => Event::Advance { value: e.value.clone(), forward: e.forward },
            Signal::blurred(e) => Event::Blur { value: e.value.clone() },
            Signal::navigated(e) => Event::Navigation {
                key: e.key.clone(), value: e.value.clone(), shift: e.shift, command: e.command,
            },
            Signal::entered(_) => {
                if self.options.select_all { self.select_all(cx); }
                return;
            }
            Signal::stepped(e) => {
                let Some(numeric) = &self.options.numeric else { return };
                let value = numeric.stepped(&e.value, e.up);
                self.write(value.clone(), None, cx);
                Event::Changed { value, composing: false }
            }
        };
        self.publish(event, window, cx);
    }

    pub fn value(&self, cx: &App) -> String {
        self.proto.read(cx).projection().value().to_owned()
    }

    pub fn is_composing(&self, cx: &App) -> bool {
        self.proto.read(cx).projection().composing()
    }

    pub fn has_focus(&self, cx: &App) -> bool {
        self.proto.read(cx).projection().focused()
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.proto.update(cx, |proto, cx| proto.actions(cx).focusSelf(window));
    }

    pub fn set(&self, value: &str, cx: &mut Context<Self>) {
        self.write(single_line(value), None, cx);
    }

    /// Writes another text and selects `selection` in it, or all of it.
    fn write(&self, value: String, selection: Option<Range<usize>>, cx: &mut Context<Self>) {
        let all = 0..value.encode_utf16().count();
        let selection = selection.unwrap_or(all);
        let select = move |proto: &Entity<VerdantTextField>, cx: &mut App| {
            proto.update(cx, |proto, cx| proto.actions(cx).select(selection.start as f64, selection.end as f64));
        };
        match self.proto.update(cx, |proto, cx| proto.actions(cx).replace(value)) {
            // The text follows the signal that is on its way.
            ActionOutcome::Queued => {
                let proto = self.proto.clone();
                cx.defer(move |cx| select(&proto, cx));
            }
            _ => select(&self.proto, cx),
        }
    }

    fn select_all(&self, cx: &mut Context<Self>) {
        let end = self.value(cx).encode_utf16().count() as f64;
        self.proto.update(cx, |proto, cx| proto.actions(cx).select(0., end));
    }

    pub fn request_submit(&self, cx: &mut Context<Self>) {
        self.proto.update(cx, |proto, cx| proto.actions(cx).submit());
    }

    pub fn request_cancel(&self, cx: &mut Context<Self>) {
        self.proto.update(cx, |proto, cx| proto.actions(cx).cancel());
    }

    fn request_advance(&self, forward: bool, cx: &mut Context<Self>) {
        self.proto.update(cx, |proto, cx| proto.actions(cx).advance(forward));
    }

    fn publish(&mut self, event: Event, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(callback) = self.callback.clone() {
            callback(event.clone(), window, cx);
        }
        cx.emit(event);
    }
}

/// A key that the field took, or that moves in its text, is not a command of what is behind it.
fn keep_key(event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    let moves = matches!(event.keystroke.key.as_str(), "left" | "right" | "home" | "end" | "backspace" | "delete");
    if window.default_prevented() || moves {
        window.prevent_default();
        cx.stop_propagation();
    }
}

impl Render for Field {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = super::adw::theme();
        let colors = TextControlColors {
            selection: crate::theme::with_alpha(theme.accent, 0.35).into(),
            caret: theme.accent.into(),
        };
        if cx.try_global::<TextControlColors>() != Some(&colors) { cx.set_global(colors); }
        div().w_full().min_w_0().when(self.options.inline, |d| d.h_full())
            .on_key_down(keep_key)
            .child(self.proto.clone())
    }
}

#[derive(IntoElement)]
pub(crate) struct Inline {
    key: SharedString,
    label: String,
    value: String,
    options: Options,
    callback: Callback,
    commands: Option<Commands>,
}

pub(crate) fn inline(
    key: impl Into<SharedString>,
    label: impl Into<String>,
    value: impl Into<String>,
    options: Options,
    callback: impl Fn(Event, &mut Window, &mut App) + 'static,
) -> Inline {
    Inline {
        key: key.into(),
        label: label.into(),
        value: value.into(),
        options,
        callback: Rc::new(callback),
        commands: None,
    }
}

impl Inline {
    pub fn commands(mut self, commands: Commands) -> Self {
        self.commands = Some(commands);
        self
    }
}

impl RenderOnce for Inline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (label, value, options) = (self.label, self.value.clone(), self.options);
        let field = window.use_keyed_state(self.key, cx, move |window, cx| Field::create(&label, &value, options, window, cx));
        field.update(cx, |field, cx| {
            field.callback = Some(self.callback);
            let value = single_line(&self.value);
            if field.value(cx) != value { field.write(value, None, cx); }
        });
        if let Some(commands) = self.commands {
            *commands.0.borrow_mut() = Some(field.downgrade());
        }
        field
    }
}

/// What the buttons beside a field ask of it.
#[derive(Clone, Default)]
pub(crate) struct Commands(Rc<RefCell<Option<gpui::WeakEntity<Field>>>>);

impl Commands {
    fn with(&self, cx: &mut App, act: impl FnOnce(&mut Field, &mut Context<Field>)) {
        let field = self.0.borrow().clone();
        if let Some(field) = field { let _ = field.update(cx, act); }
    }

    pub fn submit(&self, cx: &mut App) {
        self.with(cx, |field, cx| field.request_submit(cx));
    }

    pub fn cancel(&self, cx: &mut App) {
        self.with(cx, |field, cx| field.request_cancel(cx));
    }

    pub fn advance(&self, forward: bool, cx: &mut App) {
        self.with(cx, |field, cx| field.request_advance(forward, cx));
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.with(cx, |field, cx| field.focus(window, cx));
    }

    pub fn replace(&self, value: &str, selection: Option<Range<usize>>, window: &mut Window, cx: &mut App) {
        self.with(cx, |field, cx| {
            if field.is_composing(cx) { return; }
            let value = single_line(value);
            field.write(value.clone(), selection, cx);
            field.publish(Event::Replaced { value }, window, cx);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, WindowHandle, px, size};

    struct Harness {
        field: Entity<Field>,
        events: Vec<Event>,
        behind: Vec<String>,
    }
    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full()
                .on_key_down(cx.listener(|host, event: &KeyDownEvent, _, _| host.behind.push(event.keystroke.key.clone())))
                .child(self.field.clone())
        }
    }

    fn open(cx: &mut TestAppContext, value: &str, numeric: bool) -> WindowHandle<Harness> {
        let value = value.to_owned();
        let window = cx.open_window(size(px(360.), px(100.)), move |window, cx| {
            let field = Field::with_options(
                "Text",
                &value,
                Options {
                    auto_focus: true,
                    select_all: true,
                    submit_on_enter: true,
                    cancel_on_escape: true,
                    advance_on_tab: true,
                    numeric: numeric.then_some(Numeric { min: 1.0, max: 32767.0, step: 1.0, default: 480.0 }),
                    ..Default::default()
                },
                window,
                cx,
            );
            cx.subscribe_in(&field, window, |view: &mut Harness, _, event, _, _| {
                view.events.push(event.clone());
            })
            .detach();
            Harness { field, events: Vec::new(), behind: Vec::new() }
        });
        window.update(cx, |_, window, _| window.activate_window()).unwrap();
        crate::native_test_support::frames(window, cx);
        window
    }

    #[gpui::test]
    fn native_text_field_handles_unicode_utf16_ime_and_numeric_stepping(cx: &mut TestAppContext) {
        let window = open(cx, "a😀候", false);
        cx.simulate_input(window.into(), "xyz");
        crate::native_test_support::frames(window, cx);
        window
            .update(cx, |host, _, cx| {
                assert_eq!(host.field.read(cx).value(cx), "xyz");
            })
            .unwrap();
        cx.simulate_keystrokes(window.into(), "ctrl-z");
        crate::native_test_support::frames(window, cx);
        window
            .update(cx, |host, _, cx| {
                assert_eq!(host.field.read(cx).value(cx), "a😀候");
            })
            .unwrap();

        let num_win = open(cx, "", true);
        cx.simulate_keystrokes(num_win.into(), "up");
        crate::native_test_support::frames(num_win, cx);
        num_win
            .update(cx, |host, _, cx| {
                assert_eq!(host.field.read(cx).value(cx), "481");
            })
            .unwrap();
    }

    #[gpui::test]
    fn its_own_keys_reach_nothing_behind_it_and_answer_in_order(cx: &mut TestAppContext) {
        let window = open(cx, "seed", false);
        cx.simulate_input(window.into(), "la");
        cx.simulate_keystrokes(window.into(), "enter shift-tab escape left");
        crate::native_test_support::frames(window, cx);
        window
            .update(cx, |host, _, cx| {
                assert!(!host.behind.iter().any(|key| ["enter", "tab", "escape", "left"].contains(&key.as_str())), "{:?}", host.behind);
                assert_eq!(host.field.read(cx).value(cx), "la");
                assert_eq!(host.events[1..], [
                    Event::Changed { value: "la".into(), composing: false },
                    Event::Submit { value: "la".into() },
                    Event::Advance { value: "la".into(), forward: false },
                    Event::Cancel,
                ]);
                // Two answers in one turn: the second sees the text of the first.
                host.field.update(cx, |field, cx| {
                    field.set("next", cx);
                    field.request_submit(cx);
                });
                host.events.clear();
            })
            .unwrap();
        cx.run_until_parked();
        window
            .update(cx, |host, _, _| assert_eq!(host.events, [Event::Submit { value: "next".into() }]))
            .unwrap();
    }
}
