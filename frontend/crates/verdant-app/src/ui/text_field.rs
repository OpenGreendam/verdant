//! Native GPUI TextField implementing `EntityInputHandler` with IME
//! composition, UTF-16 selection & bounds mapping, clipboard, text undo/redo,
//! and optional numeric stepping.

use std::{
    cell::{Cell, RefCell},
    ops::Range,
    rc::Rc,
};

use gpui::{
    AccessibleAction, App, AppContext, Bounds, Context, ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle,
    Focusable, FontRun, Hsla, IntoElement, KeyDownEvent, Pixels, Point, Render, RenderOnce, Role, ShapedLine, SharedString,
    Subscription, TextInputConfiguration, TextRun, UTF16Selection, Window, canvas, div, fill, prelude::*, px,
};
use verdant_text_field::{
    VerdantTextField, VerdantTextFieldProps, VerdantTextFieldSignal,
};

use super::UiAuthority;
use crate::theme::Theme;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TextFieldProps {
    pub id: gpui::ElementId,
    pub label: SharedString,
    pub value: SharedString,
    pub placeholder: SharedString,
    pub read_only: bool,
    pub disabled: bool,
    pub multiline: bool,
    pub numeric: Option<Numeric>,
    pub authority: UiAuthority,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TextFieldProjection {
    pub value: SharedString,
    pub composing: bool,
    pub selection_utf16: Range<usize>,
    pub focused: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TextFieldEvent {
    Changed { value: String, composing: bool },
    Submit(String),
    Cancel,
    Advance { value: String, forward: bool },
    Blur(String),
}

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

type Callback = Rc<dyn Fn(Event, &mut Window, &mut App)>;

#[derive(Clone)]
struct UndoEntry {
    text: String,
    selection: Range<usize>,
}

pub(crate) struct Field {
    pub focus: FocusHandle,
    label: String,
    value: String,
    selection: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    theme: Theme,
    options: Options,
    undo_stack: Vec<UndoEntry>,
    redo_stack: Vec<UndoEntry>,
    typing_coalescing: bool,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    was_focused: bool,
    callback: Option<Callback>,
    /// Compiled `text-field` state machine. The host keeps GPUI `InputHandler`
    /// ownership; the component owns value/selection/composing bookkeeping and
    /// every typed signal the host re-emits as a native event.
    proto: Entity<VerdantTextField>,
    was_compiled_focused: bool,
    /// Set when an IME composition boundary ends, so the compiled `editText`
    /// call that follows it can emit `compositionEnded` in the same commit.
    ended_composition: bool,
    _signal_subscription: Subscription,
}

impl EventEmitter<Event> for Field {}

impl Focusable for Field {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn sanitize_single_line(text: &str) -> String {
    text.chars().filter(|&c| c != '\r' && c != '\n').collect()
}

fn utf16_to_byte(text: &str, utf16_offset: usize) -> usize {
    let mut u16_count = 0;
    for (byte_idx, ch) in text.char_indices() {
        if u16_count >= utf16_offset {
            return byte_idx;
        }
        u16_count += ch.len_utf16();
    }
    text.len()
}

fn byte_to_utf16(text: &str, byte_offset: usize) -> usize {
    let clamped = clamp_char_boundary(text, byte_offset);
    text[..clamped].encode_utf16().count()
}

fn byte_to_char_offset(text: &str, byte_offset: usize) -> usize {
    text[..clamp_char_boundary(text, byte_offset)].chars().count()
}

fn char_to_byte_offset(text: &str, character_offset: usize) -> usize {
    text.char_indices().nth(character_offset).map_or(text.len(), |(byte_offset, _)| byte_offset)
}

fn accessibility_text_run(value: &str) -> gpui::accesskit::Node {
    let mut run = gpui::accesskit::Node::new(Role::TextRun);
    run.set_value(value.to_owned());
    run.set_character_lengths(value.chars().map(|character| character.len_utf8() as u8).collect::<Vec<_>>());
    run
}

fn accessibility_text_selection(
    run_id: gpui::accesskit::NodeId,
    start: usize,
    end: usize,
    reversed: bool,
) -> gpui::accesskit::TextSelection {
    let (anchor, focus) = if reversed { (end, start) } else { (start, end) };
    gpui::accesskit::TextSelection {
        anchor: gpui::accesskit::TextPosition { node: run_id, character_index: anchor },
        focus: gpui::accesskit::TextPosition { node: run_id, character_index: focus },
    }
}

fn clamp_char_boundary(text: &str, mut idx: usize) -> usize {
    idx = idx.min(text.len());
    while idx > 0 && !text.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn prev_char_boundary(text: &str, idx: usize) -> usize {
    let idx = clamp_char_boundary(text, idx);
    if idx == 0 {
        return 0;
    }
    text[..idx].char_indices().next_back().map_or(0, |(pos, _)| pos)
}

fn next_char_boundary(text: &str, idx: usize) -> usize {
    let idx = clamp_char_boundary(text, idx);
    if idx >= text.len() {
        return text.len();
    }
    text[idx..].chars().next().map_or(text.len(), |ch| idx + ch.len_utf8())
}

impl Field {
    pub fn new(label: &str, value: &str, theme: Theme, window: &mut Window, cx: &mut App) -> Entity<Self> {
        Self::with_options(label, value, theme, Options::default(), window, cx)
    }

    pub fn with_options(label: &str, value: &str, theme: Theme, options: Options, window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::create(label, value, theme, options, window, cx))
    }

    fn create(label: &str, value: &str, theme: Theme, options: Options, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let initial = sanitize_single_line(value);
        let focus = cx.focus_handle().tab_stop(true);
        if options.auto_focus {
            let f = focus.clone();
            window.defer(cx, move |window, cx| {
                window.focus(&f, cx);
                window.notify_text_selection_changed(&f);
            });
        }
        cx.on_blur(&focus, window, |this: &mut Self, window, cx| {
            this.marked_range = None;
            this.sync_compiled(cx);
            let committed = matches!(
                this.proto.update(cx, |ctrl, cx| ctrl.actions(cx).blur()),
                ::proto_ui_gpui_support::ActionOutcome::Committed
            );
            // The compiled `blur` action only emits `blurred` when the prototype
            // asked for commit-on-blur; the host keeps the same rule it had before.
            if committed && this.options.commit_on_blur {
                let val = this.value.clone();
                this.publish(Event::Blur { value: val }, window, cx);
            }
            cx.notify();
        })
        .detach();

        let proto = cx.new(|_| {
            VerdantTextField::new(VerdantTextFieldProps {
                label: label.to_owned(),
                initialValue: initial.clone(),
                readOnly: false,
                disabled: false,
                submitOnEnter: options.submit_on_enter,
                cancelOnEscape: options.cancel_on_escape,
                advanceOnTab: options.advance_on_tab,
                commitOnBlur: options.commit_on_blur,
                searchNavigation: options.search_navigation,
                hasNumeric: options.numeric.is_some(),
            })
        });
        // The compiled initializer selects the same caret the host renders from.
        let compiled_selection = proto.read(cx).projection();
        let start = utf16_to_byte(&initial, compiled_selection.selStartUtf16() as usize);
        let end = utf16_to_byte(&initial, compiled_selection.selEndUtf16() as usize);
        let selection = if options.select_all {
            0..initial.len()
        } else {
            start.min(end)..start.max(end)
        };

        let subscription = cx.subscribe(
            &proto,
            move |this: &mut Self, _proto, signal: &VerdantTextFieldSignal, cx| {
                // The compiled `blur` action already published the native `Blur`
                // event from the `on_blur` handler, so the signal that follows it
                // must not publish a second one.
                let _ = signal;
                this.on_compiled_signal(cx);
            },
        );

        Self {
            focus,
            label: label.to_owned(),
            value: initial,
            selection,
            selection_reversed: false,
            marked_range: None,
            theme,
            options,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            typing_coalescing: false,
            last_layout: None,
            last_bounds: None,
            was_focused: false,
            callback: None,
            proto,
            was_compiled_focused: false,
            ended_composition: false,
            _signal_subscription: subscription,
        }
    }

    /// Push the host's authoritative text, selection and composing state into the
    /// compiled component. Called before every action that depends on it, so the
    /// component always decides with the same inputs the host rendered from.
    fn sync_compiled(&mut self, cx: &mut Context<Self>) {
        let value = self.value.clone();
        let sel_start = byte_to_utf16(&value, self.selection.start) as f64;
        let sel_end = byte_to_utf16(&value, self.selection.end) as f64;
        let composing = self.marked_range.is_some();
        let coalescing = self.typing_coalescing;
        let projection = self.proto.read(cx).projection();
        let unchanged = projection.value() == value.as_str()
            && projection.selStartUtf16() == sel_start
            && projection.selEndUtf16() == sel_end
            && projection.composing() == composing
            && projection.typingCoalescing() == coalescing;
        if unchanged {
            return;
        }
        self.proto.update(cx, |ctrl, cx| {
            let _ = ctrl
                .actions(cx)
                .syncValue(value, sel_start, sel_end, composing, coalescing);
        });
    }

    /// Mirror the compiled `focused` flag into the host and repaint when the
    /// component's own bookkeeping changes under it.
    ///
    /// The host deliberately does *not* re-emit native events from signals: it
    /// already publishes exactly one native event per input, and only after the
    /// corresponding compiled action admitted it (see `admit_edit`). Re-emitting
    /// here would fire every `Changed` twice.
    fn on_compiled_signal(&mut self, cx: &mut Context<Self>) {
        let focused = self.proto.read(cx).projection().focused();
        if focused != self.was_compiled_focused {
            self.was_compiled_focused = focused;
            cx.notify();
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn is_composing(&self) -> bool {
        self.marked_range.is_some()
    }

    pub fn projection(&self, window: &Window) -> TextFieldProjection {
        TextFieldProjection {
            value: self.value.clone().into(),
            composing: self.is_composing(),
            selection_utf16: byte_to_utf16(&self.value, self.selection.start)..byte_to_utf16(&self.value, self.selection.end),
            focused: self.focus.is_focused(window),
        }
    }

    pub fn set(&mut self, value: &str, cx: &mut Context<Self>) {
        let clean = sanitize_single_line(value);
        self.value = clean;
        self.marked_range = None;
        self.selection = 0..self.value.len();
        self.selection_reversed = false;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.typing_coalescing = false;
        self.sync_compiled(cx);
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    pub fn set_selection(&mut self, selection_utf16: Range<usize>, cx: &mut Context<Self>) {
        let start = utf16_to_byte(&self.value, selection_utf16.start);
        let end = utf16_to_byte(&self.value, selection_utf16.end);
        self.selection = start.min(end)..start.max(end);
        self.selection_reversed = false;
        // Keep the compiled selection in step so a later `editText` sees the same
        // anchors the host just applied.
        let sel_start = byte_to_utf16(&self.value, self.selection.start) as f64;
        let sel_end = byte_to_utf16(&self.value, self.selection.end) as f64;
        self.proto.update(cx, |ctrl, cx| {
            let _ = ctrl
                .actions(cx)
                .setSelection(sel_start, sel_end, false);
        });
        cx.notify();
    }

    pub fn request_submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_compiled(cx);
        let committed = matches!(
            self.proto.update(cx, |ctrl, cx| ctrl.actions(cx).submit()),
            ::proto_ui_gpui_support::ActionOutcome::Committed
        );
        if !committed {
            return;
        }
        let value = self.value.clone();
        self.publish(Event::Submit { value }, window, cx);
    }

    pub fn request_cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_compiled(cx);
        let committed = matches!(
            self.proto.update(cx, |ctrl, cx| ctrl.actions(cx).cancel()),
            ::proto_ui_gpui_support::ActionOutcome::Committed
        );
        if !committed {
            return;
        }
        self.publish(Event::Cancel, window, cx);
    }

    pub fn request_advance(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_compiled(cx);
        let committed = matches!(
            self.proto.update(cx, |ctrl, cx| ctrl.actions(cx).advance(forward)),
            ::proto_ui_gpui_support::ActionOutcome::Committed
        );
        if !committed {
            return;
        }
        let value = self.value.clone();
        self.publish(Event::Advance { value, forward }, window, cx);
    }

    fn publish(&mut self, event: Event, window: &mut Window, cx: &mut Context<Self>) {
        // A text edit is admitted by the compiled `text-field` state machine
        // first, so the prototype's own disabled / read-only rule is what rejects
        // it rather than a host-side duplicate check. Boundary reports
        // (`CompositionEnd`, `Replaced`) carry no new text and pass through.
        if matches!(event, Event::Changed { .. }) && !self.admit_edit(&event, cx) {
            return;
        }
        if let Some(cb) = self.callback.clone() {
            cb(event.clone(), window, cx);
        }
        cx.emit(event);
    }

    /// Stage the pending text into the compiled component and publish the host
    /// event only when the `editText` action committed.
    fn admit_edit(&mut self, event: &Event, cx: &mut Context<Self>) -> bool {
        let Event::Changed { value, composing } = event else {
            return true;
        };
        self.sync_compiled(cx);
        let value = value.clone();
        let composing = *composing;
        let sel_start = byte_to_utf16(&self.value, self.selection.start) as f64;
        let sel_end = byte_to_utf16(&self.value, self.selection.end) as f64;
        let ended_composition = self.ended_composition;
        self.ended_composition = false;
        let admitted = matches!(
            self.proto.update(cx, |ctrl, cx| ctrl
                .actions(cx)
                .editText(value, sel_start, sel_end, composing, ended_composition, self.typing_coalescing)),
            ::proto_ui_gpui_support::ActionOutcome::Committed
        );
        if admitted {
            // Mirror exactly what the state machine committed, so a rejected
            // write can never leave a host-side value the component does not hold.
            self.value = self.proto.read(cx).projection().value().to_owned();
        }
        admitted
    }

/// Route a keyboard search navigation through the compiled `navigate` action,
    /// then publish the native event from the value the component reports.
    fn navigate_compiled(
        &mut self,
        key: &str,
        shift: bool,
        command: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.sync_compiled(cx);
        let committed = matches!(
            self.proto.update(cx, |ctrl, cx| ctrl
                .actions(cx)
                .navigate(key.to_owned(), shift, command)),
            ::proto_ui_gpui_support::ActionOutcome::Committed
        );
        if !committed {
            return;
        }
        let value = self.proto.read(cx).projection().value().to_owned();
        self.publish(
            Event::Navigation { key: key.to_owned(), value, shift, command },
            window,
            cx,
        );
    }

    /// Run a compiled action and report whether it committed, so a rejected
    /// action never reaches the host callback or the domain listeners.
    fn push_undo(&mut self) {
        self.undo_stack.push(UndoEntry { text: self.value.clone(), selection: self.selection.clone() });
        if self.undo_stack.len() > 200 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn cursor(&self) -> usize {
        if self.selection_reversed { self.selection.start } else { self.selection.end }
    }

    fn move_cursor(&mut self, pos: usize, extend: bool, cx: &mut Context<Self>) {
        let pos = clamp_char_boundary(&self.value, pos);
        if extend {
            let anchor = if self.selection_reversed { self.selection.end } else { self.selection.start };
            if pos < anchor {
                self.selection = pos..anchor;
                self.selection_reversed = true;
            } else {
                self.selection = anchor..pos;
                self.selection_reversed = false;
            }
        } else {
            self.selection = pos..pos;
            self.selection_reversed = false;
        }
        cx.notify();
    }

    fn step_numeric(&mut self, dir: f64, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(num) = &self.options.numeric else {
            return false;
        };
        let base = self.value.trim().parse::<f64>().unwrap_or(num.default);
        let next = (base + dir * num.step).clamp(num.min, num.max);
        let formatted = if (next.fract()).abs() < 1e-9 { format!("{}", next.round() as i64) } else { format!("{next:.2}") };
        self.push_undo();
        self.typing_coalescing = false;
        self.value = formatted.clone();
        self.selection = 0..self.value.len();
        self.selection_reversed = false;
        self.publish(Event::Changed { value: formatted, composing: false }, window, cx);
        window.notify_text_input_changed(&self.focus);
        cx.notify();
        true
    }

    fn handle_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let mods = event.keystroke.modifiers;
        let cmd = mods.control || mods.platform;
        let shift = mods.shift;
        let key = event.keystroke.key.as_str();

        if self.is_composing() {
            // While IME is composing, let IME/platform handle Space/Enter/Escape/arrows.
            return;
        }

        if self.options.search_navigation && cmd && !shift && key.eq_ignore_ascii_case("f") {
            self.navigate_compiled("f", false, true, window, cx);
            window.prevent_default();
            cx.stop_propagation();
            return;
        }

        match key {
            "enter" => {
                if self.options.search_navigation {
                    self.navigate_compiled("Enter", shift, cmd, window, cx);
                }
                if self.options.submit_on_enter {
                    let val = self.value.clone();
                    self.publish(Event::Submit { value: val }, window, cx);
                }
                window.prevent_default();
                cx.stop_propagation();
            }
            "escape" => {
                if self.options.search_navigation {
                    self.navigate_compiled("Escape", shift, cmd, window, cx);
                }
                if self.options.cancel_on_escape {
                    self.publish(Event::Cancel, window, cx);
                }
                window.prevent_default();
                cx.stop_propagation();
            }
            "tab" if self.options.advance_on_tab => {
                let val = self.value.clone();
                self.publish(Event::Advance { value: val, forward: !shift }, window, cx);
                window.prevent_default();
                cx.stop_propagation();
            }
            "up" if self.options.numeric.is_some() => {
                self.step_numeric(1.0, window, cx);
                window.prevent_default();
                cx.stop_propagation();
            }
            "down" if self.options.numeric.is_some() => {
                self.step_numeric(-1.0, window, cx);
                window.prevent_default();
                cx.stop_propagation();
            }
            "up" if self.options.search_navigation => {
                self.navigate_compiled("ArrowUp", shift, cmd, window, cx);
                window.prevent_default();
                cx.stop_propagation();
            }
            "down" if self.options.search_navigation => {
                self.navigate_compiled("ArrowDown", shift, cmd, window, cx);
                window.prevent_default();
                cx.stop_propagation();
            }
            "left" => {
                let next = prev_char_boundary(&self.value, self.cursor());
                let pos = if !shift && !self.selection.is_empty() { self.selection.start } else { next };
                self.move_cursor(pos, shift, cx);
                window.notify_text_selection_changed(&self.focus);
                window.prevent_default();
                cx.stop_propagation();
            }
            "right" => {
                let next = next_char_boundary(&self.value, self.cursor());
                let pos = if !shift && !self.selection.is_empty() { self.selection.end } else { next };
                self.move_cursor(pos, shift, cx);
                window.notify_text_selection_changed(&self.focus);
                window.prevent_default();
                cx.stop_propagation();
            }
            "home" => {
                self.move_cursor(0, shift, cx);
                window.notify_text_selection_changed(&self.focus);
                window.prevent_default();
                cx.stop_propagation();
            }
            "end" => {
                self.move_cursor(self.value.len(), shift, cx);
                window.notify_text_selection_changed(&self.focus);
                window.prevent_default();
                cx.stop_propagation();
            }
            "backspace" => {
                let range = if !self.selection.is_empty() {
                    self.selection.clone()
                } else {
                    let prev = prev_char_boundary(&self.value, self.selection.start);
                    prev..self.selection.start
                };
                if !range.is_empty() {
                    let r16 = byte_to_utf16(&self.value, range.start)..byte_to_utf16(&self.value, range.end);
                    EntityInputHandler::replace_text_in_range(self, Some(r16), "", window, cx);
                }
                window.prevent_default();
                cx.stop_propagation();
            }
            "delete" => {
                let range = if !self.selection.is_empty() {
                    self.selection.clone()
                } else {
                    let next = next_char_boundary(&self.value, self.selection.end);
                    self.selection.end..next
                };
                if !range.is_empty() {
                    let r16 = byte_to_utf16(&self.value, range.start)..byte_to_utf16(&self.value, range.end);
                    EntityInputHandler::replace_text_in_range(self, Some(r16), "", window, cx);
                }
                window.prevent_default();
                cx.stop_propagation();
            }
            "a" if cmd => {
                self.selection = 0..self.value.len();
                self.selection_reversed = false;
                window.notify_text_selection_changed(&self.focus);
                window.prevent_default();
                cx.stop_propagation();
                cx.notify();
            }
            "c" if cmd => {
                if !self.selection.is_empty() {
                    let selected = self.value[self.selection.clone()].to_owned();
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(selected));
                }
                window.prevent_default();
                cx.stop_propagation();
            }
            "x" if cmd => {
                if !self.selection.is_empty() {
                    let selected = self.value[self.selection.clone()].to_owned();
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(selected));
                    let r16 = byte_to_utf16(&self.value, self.selection.start)..byte_to_utf16(&self.value, self.selection.end);
                    EntityInputHandler::replace_text_in_range(self, Some(r16), "", window, cx);
                }
                window.prevent_default();
                cx.stop_propagation();
            }
            "v" if cmd => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    EntityInputHandler::replace_text_in_range(self, None, &text, window, cx);
                }
                window.prevent_default();
                cx.stop_propagation();
            }
            "z" if cmd && !shift => {
                if let Some(entry) = self.undo_stack.pop() {
                    self.redo_stack.push(UndoEntry { text: self.value.clone(), selection: self.selection.clone() });
                    self.value = entry.text;
                    self.selection = entry.selection;
                    self.selection_reversed = false;
                    let val = self.value.clone();
                    self.publish(Event::Changed { value: val, composing: false }, window, cx);
                    window.notify_text_input_changed(&self.focus);
                    cx.notify();
                }
                window.prevent_default();
                cx.stop_propagation();
            }
            "z" if cmd && shift => {
                if let Some(entry) = self.redo_stack.pop() {
                    self.undo_stack.push(UndoEntry { text: self.value.clone(), selection: self.selection.clone() });
                    self.value = entry.text;
                    self.selection = entry.selection;
                    self.selection_reversed = false;
                    let val = self.value.clone();
                    self.publish(Event::Changed { value: val, composing: false }, window, cx);
                    window.notify_text_input_changed(&self.focus);
                    cx.notify();
                }
                window.prevent_default();
                cx.stop_propagation();
            }
            "y" if cmd => {
                if let Some(entry) = self.redo_stack.pop() {
                    self.undo_stack.push(UndoEntry { text: self.value.clone(), selection: self.selection.clone() });
                    self.value = entry.text;
                    self.selection = entry.selection;
                    self.selection_reversed = false;
                    let val = self.value.clone();
                    self.publish(Event::Changed { value: val, composing: false }, window, cx);
                    window.notify_text_input_changed(&self.focus);
                    cx.notify();
                }
                window.prevent_default();
                cx.stop_propagation();
            }
            _ => {}
        }
    }
}

impl gpui::EntityInputHandler for Field {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let start = utf16_to_byte(&self.value, range_utf16.start);
        let end = utf16_to_byte(&self.value, range_utf16.end);
        let r = start.min(end)..start.max(end);
        *adjusted_range = Some(byte_to_utf16(&self.value, r.start)..byte_to_utf16(&self.value, r.end));
        Some(self.value[r].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: byte_to_utf16(&self.value, self.selection.start)..byte_to_utf16(&self.value, self.selection.end),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(&self, _window: &mut Window, _cx: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked_range.as_ref().map(|r| byte_to_utf16(&self.value, r.start)..byte_to_utf16(&self.value, r.end))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked_range.take().is_some() {
            // The compiled `editText` that follows emits `compositionEnded` in the
            // same commit, so the host records the boundary instead of publishing
            // a second native event of its own.
            self.ended_composition = true;
            let val = self.value.clone();
            self.publish(Event::CompositionEnd { value: val }, window, cx);
            cx.notify();
        }
    }

    fn replace_text_in_range(&mut self, range_utf16: Option<Range<usize>>, new_text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let clean = sanitize_single_line(new_text);
        let range = range_utf16
            .as_ref()
            .map(|r| utf16_to_byte(&self.value, r.start)..utf16_to_byte(&self.value, r.end))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selection.clone());
        let range = clamp_char_boundary(&self.value, range.start)..clamp_char_boundary(&self.value, range.end);
        let was_composing = self.marked_range.take().is_some();

        let coalescable = !was_composing && range_utf16.is_none() && range.is_empty() && !clean.is_empty();
        if !(coalescable && self.typing_coalescing) {
            self.push_undo();
        }
        self.typing_coalescing = !was_composing && !clean.is_empty();
        self.value.replace_range(range.clone(), &clean);
        let caret = range.start + clean.len();
        self.selection = caret..caret;
        self.selection_reversed = false;

        let val = self.value.clone();
        if was_composing {
            self.publish(Event::CompositionEnd { value: val.clone() }, window, cx);
        }
        self.publish(Event::Changed { value: val, composing: false }, window, cx);
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let clean = sanitize_single_line(new_text);
        let range = range_utf16
            .as_ref()
            .map(|r| utf16_to_byte(&self.value, r.start)..utf16_to_byte(&self.value, r.end))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selection.clone());
        let range = clamp_char_boundary(&self.value, range.start)..clamp_char_boundary(&self.value, range.end);

        self.value.replace_range(range.clone(), &clean);
        let marked_end = range.start + clean.len();
        self.marked_range = (!clean.is_empty()).then_some(range.start..marked_end);

        if let Some(sel16) = new_selected_range_utf16 {
            let rel_start = utf16_to_byte(&clean, sel16.start);
            let rel_end = utf16_to_byte(&clean, sel16.end);
            self.selection = (range.start + rel_start)..(range.start + rel_end);
        } else {
            self.selection = marked_end..marked_end;
        }
        self.selection_reversed = false;

        let val = self.value.clone();
        self.publish(Event::Changed { value: val, composing: self.marked_range.is_some() }, window, cx);
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        let start = utf16_to_byte(&self.value, range_utf16.start);
        let end = utf16_to_byte(&self.value, range_utf16.end);
        let x0 = layout.x_for_index(start);
        let x1 = layout.x_for_index(end);
        Some(Bounds::from_corners(
            Point::new(bounds.left() + x0, bounds.top()),
            Point::new(bounds.left() + x1.max(x0 + px(1.0)), bounds.bottom()),
        ))
    }

    fn character_index_for_point(&mut self, point: Point<Pixels>, _window: &mut Window, _cx: &mut Context<Self>) -> Option<usize> {
        let layout = self.last_layout.as_ref()?;
        let bounds = self.last_bounds?;
        let local_x = (point.x - bounds.left()).max(px(0.0));
        let byte_idx = layout.closest_index_for_x(local_x);
        Some(byte_to_utf16(&self.value, byte_idx))
    }

    fn set_selected_text_range(&mut self, range_utf16: Range<usize>, _window: &mut Window, cx: &mut Context<Self>) {
        self.set_selection(range_utf16, cx);
    }

    fn text_length_utf16(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> Option<usize> {
        Some(self.value.encode_utf16().count())
    }

    fn text_input_configuration(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> TextInputConfiguration {
        TextInputConfiguration { ..Default::default() }
    }

    fn text_input_editable_range(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> Option<Range<usize>> {
        Some(0..self.value.encode_utf16().count())
    }
}

impl Render for Field {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(window);
        if focused && !self.was_focused && self.options.select_all {
            self.selection = 0..self.value.len();
            self.selection_reversed = false;
        }
        if focused != self.was_focused {
            // Mirror focus into the compiled machine so its `focused` projection
            // matches the DOM focus the host renders from.
            self.was_compiled_focused = focused;
            self.proto.update(cx, |ctrl, cx| {
                let _ = ctrl.actions(cx).setFocused(focused);
            });
        }
        self.was_focused = focused;

        let th = self.theme;
        let display_text: SharedString = if self.value.is_empty() { self.label.clone().into() } else { self.value.clone().into() };
        let is_placeholder = self.value.is_empty();
        let text_color: Hsla = if is_placeholder { th.text_secondary.into() } else { th.text.into() };
        let sel_bg: Hsla = crate::theme::with_alpha(th.accent, 0.35).into();
        let cursor_color: Hsla = th.accent.into();
        let mark_color: Hsla = th.warning.into();
        let selection = self.selection.clone();
        let marked = self.marked_range.clone();
        let empty = is_placeholder;
        let a11y_value = self.value.clone();
        let a11y_selection_start = byte_to_char_offset(&a11y_value, selection.start);
        let a11y_selection_end = byte_to_char_offset(&a11y_value, selection.end);
        let a11y_selection_reversed = self.selection_reversed;
        let a11y_text_node = Rc::new(Cell::new(None));
        let entity = cx.entity();
        let entity_paint = entity.clone();
        let font_size = px(15.0);
        let style = window.text_style();
        let font = style.font();

        div()
            .id(SharedString::from(format!("ui-text-{}", cx.entity_id())))
            .role(Role::TextInput)
            .aria_label(self.label.clone())
            .aria_value(self.value.clone())
            .track_focus(&self.focus)
            .tab_index(0)
            .a11y_synthetic_children({
                let text_node = a11y_text_node.clone();
                move |builder| {
                    let run_id = builder.synthetic_node_id("text-run");
                    builder.push_child(run_id, accessibility_text_run(&a11y_value));
                    text_node.set(Some(run_id));
                    builder.parent_node().set_text_selection(accessibility_text_selection(
                        run_id,
                        a11y_selection_start,
                        a11y_selection_end,
                        a11y_selection_reversed,
                    ));
                }
            })
            .on_a11y_action(AccessibleAction::SetTextSelection, {
                let text_node = a11y_text_node.clone();
                let entity = entity.clone();
                move |data, window, cx| {
                    let Some(gpui::accesskit::ActionData::SetTextSelection(selection)) = data else {
                        return;
                    };
                    let Some(run_id) = text_node.get() else {
                        return;
                    };
                    if selection.anchor.node != run_id || selection.focus.node != run_id {
                        return;
                    }
                    let _ = entity.update(cx, |this, cx| {
                        let value = this.value.clone();
                        let anchor = char_to_byte_offset(&value, selection.anchor.character_index);
                        let focus = char_to_byte_offset(&value, selection.focus.character_index);
                        this.selection = anchor.min(focus)..anchor.max(focus);
                        this.selection_reversed = anchor > focus;
                        window.notify_text_selection_changed(&this.focus);
                        cx.notify();
                    });
                }
            })
            .w_full()
            .overflow_hidden()
            .text_color(th.text)
            .text_size(font_size)
            .px(px(6.0))
            .py(px(4.0))
            .when(self.options.inline, |v| v.h_full())
            .when(!self.options.inline, |v| {
                v.h(px(36.0)).flex_none().rounded(px(6.0)).bg(th.control).border_1().border_color(if focused {
                    th.accent
                } else {
                    th.shade
                })
            })
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    window.request_virtual_keyboard();
                    if let (Some(layout), Some(bounds)) = (&this.last_layout, this.last_bounds) {
                        let idx = layout.closest_index_for_x((event.position.x - bounds.left()).max(px(0.0)));
                        if event.click_count >= 2 {
                            this.selection = 0..this.value.len();
                        } else {
                            this.selection = idx..idx;
                        }
                        this.selection_reversed = false;
                        window.notify_text_selection_changed(&this.focus);
                        cx.notify();
                    }
                }),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.handle_key_down(event, window, cx);
            }))
            .child(
                canvas(
                    move |bounds, window, _| {
                        let run = TextRun {
                            len: display_text.len(),
                            font: font.clone(),
                            color: text_color,
                            background_color: None,
                            underline: None,
                            strikethrough: None,
                        };
                        let shaped = window.text_system().shape_line(display_text.clone(), font_size, &[run], None);
                        (bounds, shaped)
                    },
                    move |bounds, (_req_bounds, shaped), window, cx| {
                        let text_y = bounds.top() + (bounds.size.height - window.line_height()).max(px(0.0)) * 0.5;
                        let origin = Point::new(bounds.left(), text_y);

                        // Paint selection highlight
                        if focused && !empty && !selection.is_empty() {
                            let x0 = shaped.x_for_index(selection.start);
                            let x1 = shaped.x_for_index(selection.end);
                            window.paint_quad(fill(
                                Bounds::from_corners(Point::new(origin.x + x0, bounds.top()), Point::new(origin.x + x1, bounds.bottom())),
                                sel_bg,
                            ));
                        }

                        // Paint shaped text
                        let _ = shaped.paint(origin, font_size, gpui::TextAlign::Left, None, window, cx);

                        // Paint IME marked underline
                        if let Some(mr) = &marked {
                            let x0 = shaped.x_for_index(mr.start);
                            let x1 = shaped.x_for_index(mr.end);
                            window.paint_quad(fill(
                                Bounds::from_corners(
                                    Point::new(origin.x + x0, bounds.bottom() - px(2.0)),
                                    Point::new(origin.x + x1, bounds.bottom()),
                                ),
                                mark_color,
                            ));
                        }

                        // Paint caret
                        if focused && selection.is_empty() {
                            let idx = if empty { 0 } else { selection.start };
                            let cx_pos = shaped.x_for_index(idx);
                            window.paint_quad(fill(
                                Bounds::from_corners(
                                    Point::new(origin.x + cx_pos, bounds.top() + px(2.0)),
                                    Point::new(origin.x + cx_pos + px(1.5), bounds.bottom() - px(2.0)),
                                ),
                                cursor_color,
                            ));
                        }

                        let mut runs: Vec<FontRun> = Vec::new();
                        let _ = &mut runs;
                        entity_paint.update(cx, |this, _| {
                            this.last_layout = Some(shaped);
                            this.last_bounds = Some(bounds);
                        });
                        window.handle_input(&entity.read(cx).focus, ElementInputHandler::new(bounds, entity.clone()), cx);
                    },
                )
                .size_full(),
            )
    }
}

#[derive(IntoElement)]
pub(crate) struct Inline {
    key: SharedString,
    label: String,
    value: String,
    theme: Theme,
    options: Options,
    callback: Callback,
    selection: Option<Range<usize>>,
    commands: Option<Commands>,
}

pub(crate) fn inline(
    key: impl Into<SharedString>,
    label: impl Into<String>,
    value: impl Into<String>,
    theme: Theme,
    options: Options,
    callback: impl Fn(Event, &mut Window, &mut App) + 'static,
) -> Inline {
    Inline {
        key: key.into(),
        label: label.into(),
        value: value.into(),
        theme,
        options,
        callback: Rc::new(callback),
        selection: None,
        commands: None,
    }
}

impl Inline {
    pub fn selection(mut self, selection: Range<usize>) -> Self {
        self.selection = Some(selection);
        self
    }

    pub fn commands(mut self, commands: Commands) -> Self {
        self.commands = Some(commands);
        self
    }
}

impl RenderOnce for Inline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (label, value, theme, options) = (self.label, self.value.clone(), self.theme, self.options);
        let field = window.use_keyed_state(self.key, cx, move |window, cx| Field::create(&label, &value, theme, options, window, cx));
        field.update(cx, |field, cx| {
            field.callback = Some(self.callback);
            field.theme = self.theme;
            let clean = sanitize_single_line(&self.value);
            if field.value() != clean {
                field.set(&clean, cx);
                if let Some(sel) = self.selection {
                    field.set_selection(sel, cx);
                }
            }
        });
        if let Some(commands) = self.commands {
            *commands.0.borrow_mut() = Some(field.downgrade());
        }
        field
    }
}

#[derive(Clone, Default)]
pub(crate) struct Commands(Rc<RefCell<Option<gpui::WeakEntity<Field>>>>);

impl Commands {
    pub fn submit(&self, window: &mut Window, cx: &mut App) {
        if let Some(field) = self.0.borrow().clone() {
            let _ = field.update(cx, |f, cx| f.request_submit(window, cx));
        }
    }

    pub fn cancel(&self, window: &mut Window, cx: &mut App) {
        if let Some(field) = self.0.borrow().clone() {
            let _ = field.update(cx, |f, cx| f.request_cancel(window, cx));
        }
    }

    pub fn advance(&self, forward: bool, window: &mut Window, cx: &mut App) {
        if let Some(field) = self.0.borrow().clone() {
            let _ = field.update(cx, |f, cx| f.request_advance(forward, window, cx));
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        if let Some(field) = self.0.borrow().clone() {
            let _ = field.update(cx, |f, cx| window.focus(&f.focus, cx));
        }
    }

    pub fn replace(&self, value: &str, selection: Option<Range<usize>>, window: &mut Window, cx: &mut App) {
        let Some(field) = self.0.borrow().clone() else {
            return;
        };
        let _ = field.update(cx, |field, cx| {
            if field.is_composing() {
                return;
            }
            field.set(value, cx);
            if let Some(sel) = selection {
                field.set_selection(sel, cx);
            }
            let replaced = field.value.clone();
            field.publish(Event::Replaced { value: replaced }, window, cx);
            window.notify_text_input_changed(&field.focus);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, WindowHandle, size};

    struct Harness {
        field: Entity<Field>,
        events: Vec<Event>,
    }
    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(self.field.clone())
        }
    }

    fn open(cx: &mut TestAppContext, value: &str, numeric: bool) -> WindowHandle<Harness> {
        let value = value.to_owned();
        let window = cx.open_window(size(px(360.), px(100.)), move |window, cx| {
            let field = Field::with_options(
                "Text",
                &value,
                Theme::for_appearance(window.appearance()),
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
            Harness { field, events: Vec::new() }
        });
        window.update(cx, |_, window, _| window.activate_window()).unwrap();
        crate::native_test_support::frames(window, cx);
        window
    }

    #[test]
    fn unicode_offsets_distinguish_characters_utf16_and_bytes() {
        let text = "音😀AB";
        assert_eq!(byte_to_char_offset(text, 0), 0);
        assert_eq!(byte_to_char_offset(text, "音".len()), 1);
        assert_eq!(byte_to_char_offset(text, "音😀".len()), 2);
        assert_eq!(char_to_byte_offset(text, 0), 0);
        assert_eq!(char_to_byte_offset(text, 1), "音".len());
        assert_eq!(char_to_byte_offset(text, 2), "音😀".len());
        assert_eq!(char_to_byte_offset(text, 4), text.len());
        assert_eq!(byte_to_utf16(text, "音😀".len()), 3);
    }

    #[test]
    fn accessibility_text_run_and_selection_use_unicode_character_offsets() {
        let value = "音😀AB";
        let run = accessibility_text_run(value);
        assert_eq!(run.role(), Role::TextRun);
        assert_eq!(run.value(), Some(value));
        assert_eq!(run.character_lengths(), &[3, 4, 1, 1]);

        let run_id = gpui::accesskit::NodeId(7);
        let selection = accessibility_text_selection(run_id, 1, 3, false);
        assert_eq!(selection.anchor.node, run_id);
        assert_eq!(selection.anchor.character_index, 1);
        assert_eq!(selection.focus.node, run_id);
        assert_eq!(selection.focus.character_index, 3);

        let reversed = accessibility_text_selection(run_id, 1, 3, true);
        assert_eq!(reversed.anchor.character_index, 3);
        assert_eq!(reversed.focus.character_index, 1);
    }

    #[gpui::test]
    fn native_text_field_participates_in_tab_order(cx: &mut TestAppContext) {
        let window = open(cx, "text", false);
        window
            .update(cx, |host, _, cx| {
                let field = host.field.read(cx);
                assert!(field.focus.tab_stop);
                assert_eq!(field.focus.tab_index, 0);
            })
            .unwrap();
    }

    #[gpui::test]
    fn native_text_field_handles_unicode_utf16_ime_and_numeric_stepping(cx: &mut TestAppContext) {
        let window = open(cx, "a😀候", false);
        cx.simulate_input(window.into(), "xyz");
        crate::native_test_support::frames(window, cx);
        window
            .update(cx, |host, _, cx| {
                assert_eq!(host.field.read(cx).value(), "xyz");
            })
            .unwrap();
        cx.simulate_keystrokes(window.into(), "ctrl-z");
        crate::native_test_support::frames(window, cx);
        window
            .update(cx, |host, _, cx| {
                assert_eq!(host.field.read(cx).value(), "a😀候");
            })
            .unwrap();

        let num_win = open(cx, "", true);
        cx.simulate_keystrokes(num_win.into(), "up");
        crate::native_test_support::frames(num_win, cx);
        num_win
            .update(cx, |host, _, cx| {
                assert_eq!(host.field.read(cx).value(), "481");
            })
            .unwrap();
    }

    #[gpui::test]
    fn compiled_text_field_control_transitions_and_emits_typed_signals(cx: &mut TestAppContext) {
        let edited = Rc::new(std::cell::Cell::new(0usize));
        let observed = edited.clone();
        let control = cx.new(|_| {
            VerdantTextField::new(VerdantTextFieldProps {
                label: "Text".into(),
                initialValue: "ab".into(),
                readOnly: false,
                disabled: false,
                submitOnEnter: true,
                cancelOnEscape: true,
                advanceOnTab: true,
                commitOnBlur: false,
                searchNavigation: true,
                hasNumeric: true,
            })
        });
        cx.update(|cx| {
            cx.subscribe(&control, move |_, signal: &VerdantTextFieldSignal, _| {
                if let VerdantTextFieldSignal::submitted(_) = signal {
                    observed.set(observed.get() + 1);
                }
            })
            .detach();
            control.update(cx, |control, cx| {
                let outcome = control
                    .actions(cx)
                    .editText("xyz".into(), 0.0, 3.0, false, false, false);
                assert!(matches!(outcome, ::proto_ui_gpui_support::ActionOutcome::Committed));
                let outcome = control.actions(cx).submit();
                assert!(matches!(outcome, ::proto_ui_gpui_support::ActionOutcome::Committed));
            });
        });
        cx.run_until_parked();
        cx.read(|cx| {
            let projection = control.read(cx).projection();
            assert_eq!(projection.value(), "xyz");
            assert_eq!(projection.selStartUtf16(), 0.0);
            assert_eq!(projection.selEndUtf16(), 3.0);
            assert!(!projection.composing());
            assert!(projection.hasSelection());
        });
        assert_eq!(edited.get(), 1, "the compiled submit must emit `submitted` once");
    }

    #[gpui::test]
    fn compiled_text_field_control_rejects_disabled_edit(cx: &mut TestAppContext) {
        let changed = Rc::new(std::cell::Cell::new(0usize));
        let observed = changed.clone();
        let control = cx.new(|_| {
            VerdantTextField::new(VerdantTextFieldProps {
                label: "Text".into(),
                initialValue: "ab".into(),
                disabled: true,
                ..VerdantTextFieldProps::new()
            })
        });
        cx.update(|cx| {
            cx.subscribe(&control, move |_, signal: &VerdantTextFieldSignal, _| {
                if let VerdantTextFieldSignal::changed(_) = signal {
                    observed.set(observed.get() + 1);
                }
            })
            .detach();
            control.update(cx, |control, cx| {
                let outcome = control
                    .actions(cx)
                    .editText("no".into(), 0.0, 2.0, false, false, false);
                assert!(
                    matches!(outcome, ::proto_ui_gpui_support::ActionOutcome::Committed),
                    "the segment commits even when its guard skips the writes"
                );
            });
        });
        cx.run_until_parked();
        assert_eq!(changed.get(), 0, "a disabled prototype must not emit `changed`");
        cx.read(|cx| assert_eq!(control.read(cx).projection().value(), "ab"));
    }

    #[gpui::test]
    fn host_edit_is_admitted_by_the_compiled_state_machine(cx: &mut TestAppContext) {
        let window = open(cx, "seed", false);
        crate::native_test_support::frames(window, cx);
        window
            .update(cx, |host, window, cx| {
                // The compiled machine owns value bookkeeping, so the host must
                // mirror the value it reports after the edit rather than its own.
                host.field.update(cx, |field, cx| {
                    field.handle_key_down(
                        &gpui::KeyDownEvent {
                            keystroke: gpui::Keystroke {
                                key: "a".to_owned(),
                                key_char: Some("a".to_owned()),
                                modifiers: gpui::Modifiers::default(),
                            },
                            is_held: false,
                            prefer_character_input: false,
                        },
                        window,
                        cx,
                    );
                });
            })
            .unwrap();
        cx.run_until_parked();
        window
            .update(cx, |host, _window, cx| {
                let compiled_value = host.field.read(cx).proto.read(cx).projection().value().to_owned();
                assert_eq!(host.field.read(cx).value(), compiled_value);
            })
            .unwrap();
    }
}
