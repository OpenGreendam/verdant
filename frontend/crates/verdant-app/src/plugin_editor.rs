//! Native GPUI editors for the built-in suite. Window identity follows the
//! persisted instance UUID (or the live key for ambiguous legacy identities),
//! never its mutable slot number.
//! The editor is an inner window of the workspace. The child host remains responsible for audio; this view shares the same
//! parameter transaction, history and state cache as the docked device chain.

use gpui::{AppContext, Context, FocusHandle, FontWeight, IntoElement,
    KeyDownEvent, Render, Role, WeakEntity, Window,
    div, prelude::*, px};
use crate::devices::DeviceTarget;
use crate::editor::Editor;
use crate::windows::{InnerFrame, InnerOptions};
use verdant_plugins::InsertSpec;

#[derive(Clone)]
enum Binding {
    Insert { instance: Option<String>, key: verdant_plugins::InsertKey, id: String },
    Instrument { id: String },
}

impl Binding {
    fn id(&self) -> &str { match self { Self::Insert { id, .. } | Self::Instrument { id } => id } }
    fn identity(&self) -> String {
        match self {
            Self::Insert { instance: Some(id), .. } => format!("instance/{id}"),
            Self::Insert { key, .. } => format!("live/{}", key.0),
            Self::Instrument { id } => format!("instrument/{id}"),
        }
    }
}

pub(crate) struct NativePluginWindow {
    editor: WeakEntity<Editor>,
    frame: InnerFrame,
    project: String,
    generation: u64,
    target: DeviceTarget,
    binding: Binding,
    focus: FocusHandle,
    generic: bool,
    tools_open: bool,
    keyboard_open: bool,
    held_notes: std::collections::BTreeSet<u8>,
    preview_started: bool,
}

impl gpui::Focusable for NativePluginWindow {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle { self.focus.clone() }
}

#[derive(Clone, Copy)]
enum ToolbarAction {
    Bypass { slot: usize, expected_key: Option<verdant_plugins::InsertKey>, busy: bool },
    Generic,
    Tools,
    Keyboard,
    Close,
    MidiInput,
    MidiStop,
    Instances,
    Modulation { slot: usize, key: Option<verdant_plugins::InsertKey> },
    Zoom(f64),
    ZoomReset,
    Maximize,
}

fn toolbar_command(editor: WeakEntity<Editor>, view: WeakEntity<NativePluginWindow>, action: ToolbarAction) -> crate::devices::SemanticCommand {
    crate::devices::semantic_command(editor, view, move |view, _, window, cx| view.toolbar_action(action, window, cx))
}

impl NativePluginWindow {
    fn toolbar_action(&mut self, action: ToolbarAction, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(action, ToolbarAction::Close) {
            self.frame.close(window, cx);
            return;
        }
        let Some(editor) = self.editor.upgrade() else { return };
        let ed = editor.read(cx);
        if ed.document_generation != self.generation || ed.project().project_id != self.project { return; }
        match action {
            ToolbarAction::Generic => { self.generic = !self.generic; cx.notify(); }
            ToolbarAction::Tools => { self.tools_open = !self.tools_open; cx.notify(); }
            ToolbarAction::Keyboard => {
                self.keyboard_open = !self.keyboard_open;
                if !self.keyboard_open { self.cancel_keyboard_input(window, cx); }
                cx.notify();
            }
            ToolbarAction::Maximize => self.frame.toggle_maximized(cx),
            _ => {
                let target = self.target.clone();
                editor.update(cx, |ed, cx| match action {
                    ToolbarAction::Bypass { slot, expected_key, busy } => {
                        if !busy && expected_key.is_some_and(|key| ed.device_target_matches(&target, slot, key)) {
                            ed.toggle_device_bypass(target, slot, cx);
                        }
                    }
                    ToolbarAction::MidiInput => ed.open_device_midi_input(target, window, cx),
                    ToolbarAction::MidiStop => { ed.stop_instrument_monitor(cx); cx.notify(); }
                    ToolbarAction::Instances => {
                        let editor = cx.entity();
                        cx.defer(move |cx| crate::devices::workflow::instances::open(editor, cx));
                    }
                    ToolbarAction::Modulation { slot, key } => {
                        if let Some(key) = key { crate::devices::toggle_modulation_panel(ed, target, slot, key, cx); }
                    }
                    ToolbarAction::Zoom(delta) => {
                        let current = ed.prefs.extra.get("plugin_ui_zoom").and_then(serde_json::Value::as_f64).unwrap_or(1.);
                        ed.prefs.extra.insert("plugin_ui_zoom".into(), ((current + delta).clamp(0.75, 2.)).into());
                        ed.prefs_dirty = true; cx.notify();
                    }
                    ToolbarAction::ZoomReset => {
                        ed.prefs.extra.insert("plugin_ui_zoom".into(), 1.0.into()); ed.prefs_dirty = true; cx.notify();
                    }
                    ToolbarAction::Generic | ToolbarAction::Tools | ToolbarAction::Keyboard | ToolbarAction::Close | ToolbarAction::Maximize => unreachable!(),
                });
            }
        }
    }

    fn note(&mut self, note: u8, pressed: bool, cx: &mut gpui::App) {
        // The compiled key owns physical contacts and collapses an early
        // release before deferred delivery. This set records sounding notes.
        let changed = if pressed { self.held_notes.insert(note) } else { self.held_notes.remove(&note) };
        if !changed { return; }
        let DeviceTarget::Track(track) = &self.target else { return; };
        if !matches!(self.binding, Binding::Instrument { .. }) { return; }
        if pressed { self.preview_started = true; }
        let generation = self.generation; let id = self.binding.id().to_string();
        let _ = self.editor.update(cx, |ed, cx| {
            if ed.document_generation == generation && ed.project().track(track).and_then(|t|t.instrument()).and_then(|s|s.get("id")).and_then(serde_json::Value::as_str) == Some(id.as_str()) {
                ed.play_instrument_key(track, note, pressed, cx);
            }
        });
    }
    fn release_notes(&mut self, cx: &mut gpui::App) {
        let held: Vec<_> = self.held_notes.iter().copied().collect();
        let had_preview = std::mem::take(&mut self.preview_started);
        for key in held { self.note(key, false, cx); }
        if had_preview && matches!(self.binding, Binding::Instrument { .. }) {
            let DeviceTarget::Track(track) = &self.target else { return };
            let generation = self.generation; let id = self.binding.id().to_string();
            let _ = self.editor.update(cx, |ed, cx| {
                if ed.document_generation == generation && ed.project().track(track).and_then(|t| t.instrument())
                    .and_then(|spec| spec.get("id")).and_then(serde_json::Value::as_str) == Some(id.as_str()) {
                    ed.stop_instrument_preview(track, cx);
                }
            });
        }
    }

    fn cancel_keyboard_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Source contact retirement precedes audio release. An accepted key
        // can still be waiting in the deferred native-to-audio delivery queue.
        let scope = format!("native-keyboard-{:?}", cx.entity_id());
        crate::ui::performance_key::cancel_scope(&scope, window, cx);
        self.release_notes(cx);
    }

    /// Only open effect windows poll their own host. IPC/FFT work runs on the
    /// background executor; the render path reads the handle's cached frame.
    fn spawn_signal_poll(&self, cx: &mut Context<Self>) {
        if !matches!(self.binding, Binding::Insert { .. }) { return; }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_millis(100)).await;
                let next = this.update(cx, |view, cx| {
                    let editor = view.editor.upgrade()?;
                    let ed = editor.read(cx);
                    if ed.project().project_id != view.project || ed.document_generation != view.generation { return None; }
                    let Binding::Insert { instance, key, id } = &view.binding else { return None };
                    let specs = ed.device_insert_specs(&view.target);
                    let slot = match instance {
                        Some(instance) => instance_slot(&specs, instance),
                        None => (0..specs.len()).find(|slot| ed.live_device_insert(&view.target, *slot).is_some_and(|handle| handle.key() == *key)),
                    }?;
                    if specs[slot].id != *id { return None; }
                    let handle = ed.live_device_insert(&view.target, slot)?;
                    let reference = crate::devices::workflow::reference_handle(ed, &view.target, slot, handle.key());
                    Some((handle, reference))
                });
                let handle = match next { Ok(Some(handle)) => handle, Ok(None) => continue, Err(_) => break };
                let result = cx.background_spawn(async move {
                    handle.0.refresh_telemetry()?;
                    if let Some(reference) = handle.1 { reference.refresh_telemetry()?; }
                    Ok::<_, verdant_plugins::PluginError>(())
                }).await;
                if result.is_ok() && this.update(cx, |_, cx| cx.notify()).is_err() { break; }
            }
        }).detach();
    }
}

fn instance_slot(specs: &[InsertSpec], instance: &str) -> Option<usize> {
    if instance.is_empty() { return None; }
    let mut matching = specs.iter().enumerate().filter(|(_, spec)| spec.instance_id == instance);
    let (slot, _) = matching.next()?;
    matching.next().is_none().then_some(slot)
}

impl Editor {
    pub(crate) fn open_builtin_editor(&mut self, target: DeviceTarget, slot: usize, cx: &mut Context<Self>) {
        let specs = self.device_insert_specs(&target);
        let Some(spec) = specs.get(slot) else { return };
        let Some(handle) = self.live_device_insert(&target, slot) else { return };
        let binding = Binding::Insert {
            instance: instance_slot(&specs, &spec.instance_id).map(|_| spec.instance_id.clone()),
            key: handle.key(), id: spec.id.clone(),
        };
        self.fetch_device_params(&target, slot, cx);
        self.queue_native_window(target, binding, spec.name.clone(), cx);
    }

    pub(crate) fn open_builtin_instrument_editor(&mut self, track: &verdant_domain::TrackId, cx: &mut Context<Self>) {
        let Some(spec) = self.project().track(track).and_then(|track| track.instrument()) else { return };
        let id = spec.get("id").and_then(serde_json::Value::as_str).unwrap_or_default();
        if spec.get("format").and_then(serde_json::Value::as_str) != Some("builtin")
            || !verdant_plugins::builtin_dsp::is_builtin_instrument(id) { return; }
        let name = verdant_plugins::builtin_dsp::instrument_name(id).unwrap_or("Verdant Synth").to_string();
        self.queue_native_window(DeviceTarget::Track(track.clone()), Binding::Instrument { id: id.into() }, name, cx);
    }

    fn queue_native_window(&mut self, target: DeviceTarget, binding: Binding, name: String, cx: &mut Context<Self>) {
        let project = self.project().project_id.clone();
        let generation = self.document_generation;
        let owner = match &target { DeviceTarget::Track(track) => format!("track/{track}"), DeviceTarget::Master => "master".into() };
        let window_key = format!("{generation}/{project}/{owner}/{}", binding.identity());
        let (width, height) = crate::devices::native_editor_size(binding.id());
        let options = InnerOptions { own_header: true, owner: Some(target.clone()), ..InnerOptions::new(window_key, name, width, height).min(400., 300.) };
        let weak = cx.weak_entity();
        crate::windows::embed(cx.weak_entity(), options, cx, move |frame, window, cx| {
            let observed = weak.upgrade().expect("the editor opens its own window");
                cx.new(|cx| {
                    let focus = cx.focus_handle();
                    window.focus(&focus, cx);
                    cx.on_blur(&focus, window, |view: &mut NativePluginWindow, window, cx| {
                        let _ = view.editor.update(cx, |ed, cx| ed.cancel_device_drag_in(window.window_handle(), cx));
                    }).detach();
                    cx.observe(&observed, |_, _, cx| cx.notify()).detach();
                    // Typing plays notes only while the keyboard is in this window.
                    cx.on_focus_out(&focus, window, |view: &mut NativePluginWindow, _, window, cx| view.cancel_keyboard_input(window, cx)).detach();
                    cx.observe_window_activation(window, |view: &mut NativePluginWindow, window, cx| {
                        if !window.is_window_active() {
                            view.cancel_keyboard_input(window, cx);
                            let _ = view.editor.update(cx, |ed, cx| {
                                ed.cancel_device_drag_in(window.window_handle(), cx);
                                ed.close_menu(window, cx);
                            });
                        }
                    }).detach();
                    cx.on_release(|view: &mut NativePluginWindow, cx| {
                        let notes: Vec<_> = view.held_notes.iter().copied().collect();
                        let had_preview = view.preview_started;
                        if !had_preview && notes.is_empty() { return; }
                        let owner = view.editor.clone(); let target = view.target.clone(); let generation = view.generation;
                        let id = view.binding.id().to_string();
                        cx.defer(move |cx| {
                            let _ = owner.update(cx, |ed, cx| {
                                let DeviceTarget::Track(track) = target else { return };
                                if ed.document_generation != generation || ed.project().track(&track).and_then(|t| t.instrument())
                                    .and_then(|spec| spec.get("id")).and_then(serde_json::Value::as_str) != Some(id.as_str()) { return; }
                                for key in notes { ed.play_instrument_key(&track, key, false, cx); }
                                if had_preview { ed.stop_instrument_preview(&track, cx); }
                            });
                        });
                    }).detach();
                    let view = NativePluginWindow { editor: observed.downgrade(), frame, project, generation, target, binding, focus,
                        generic: false, tools_open: false, keyboard_open: true, held_notes: Default::default(), preview_started: false };
                    view.spawn_signal_poll(cx);
                    view
                })
        });
    }
}

impl Render for NativePluginWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(editor) = self.editor.upgrade() else {
            return div().into_any_element();
        };
        let native_entity = cx.entity();
        let keyboard_scope=format!("native-keyboard-{:?}",native_entity.entity_id());
        let keyboard_down=keyboard_scope.clone();let keyboard_up=keyboard_scope.clone();
        let instrument_window = matches!(self.binding, Binding::Instrument { .. });
        let project = &self.project;
        let generation = self.generation;
        let binding = &self.binding;
        let target = &self.target;
        let focus = self.focus.clone();
        let generic = self.generic;
        let tools_open = self.tools_open;
        let keyboard_open = self.keyboard_open;
        editor.update(cx, |ed, cx| {
            if &ed.project().project_id != project || ed.document_generation != generation {
                self.frame.close(window, cx);
                return div().into_any_element();
            }
            let th = ed.theme;
            let zoom = ed.prefs.extra.get("plugin_ui_zoom").and_then(serde_json::Value::as_f64).unwrap_or(1.).clamp(0.75, 2.);
            let editor_entity = cx.entity();
            let (slot, name, bypassed, busy, body) = match binding {
                Binding::Insert { instance, key, id } => {
                    let specs = ed.device_insert_specs(target);
                    let slot = match instance {
                        Some(instance) => instance_slot(&specs, instance),
                        None => (0..specs.len()).find(|slot| ed.live_device_insert(target, *slot).is_some_and(|handle| handle.key() == *key)),
                    }.filter(|slot| specs[*slot].id == *id);
                    let Some(slot) = slot else {
                        self.frame.close(window, cx);
                        return div().into_any_element();
                    };
                    let spec = &specs[slot];
                    ed.fetch_device_params(target, slot, cx);
                    let live = ed.live_device_insert(target, slot);
                    let running = live.as_ref().is_some_and(|handle| matches!(handle.status(), verdant_plugins::InsertStatus::Running));
                    let busy = ed.inserts_loading || live.as_ref().is_some_and(|handle| ed.plugin_busy.contains(&handle.key()));
                    let body = if let Some(handle) = live.filter(|_| running) {
                        if let Some(mut params) = ed.plugin_params.get(&handle.key()).cloned() {
                            crate::devices::preview_and_animate(ed, handle.key(), &mut params, window);
                            if generic { crate::devices::generic_editor(ed, &editor_entity, target, slot, handle.key(), &params) }
                            else { crate::devices::render_builtin_editor(ed, &editor_entity, target, slot, handle.key(), &params, cx) }
                        } else { div().p(gpui::rems(24./16.)).child("正在读取参数…").into_any_element() }
                    } else { div().p(gpui::rems(24./16.)).text_color(th.warning).child("插件未运行，工程参数已保留。请在效果器链重新加载。").into_any_element() };
                    (slot, spec.name.clone(), spec.bypass, busy, body)
                }
                Binding::Instrument { id } => {
                    let track = match target { DeviceTarget::Track(track) => track, DeviceTarget::Master => unreachable!() };
                    let current = ed.project().track(track).filter(|track| track.instrument().and_then(|spec| spec.get("id")).and_then(serde_json::Value::as_str) == Some(id.as_str()));
                    let Some(params) = current.and_then(crate::instrument::synth_params) else {
                        self.frame.close(window, cx);
                        return div().into_any_element();
                    };
                    let key = crate::instrument::instrument_key_for_generation(track, id, generation);
                    let mut descs = crate::instrument::synth_descs_for(id, &params);
                    crate::devices::preview_and_animate(ed, key, &mut descs, window);
                    let body = if generic { crate::devices::generic_editor(ed, &editor_entity, target, crate::instrument::INSTRUMENT_SLOT, key, &descs) }
                        else { crate::devices::synth_editor(ed, &editor_entity, track, key, &descs, cx) };
                    (crate::instrument::INSTRUMENT_SLOT, verdant_plugins::builtin_dsp::instrument_name(id).unwrap_or("Verdant Synth").into(), false, false, body)
                }
            };
            let is_insert = matches!(binding, Binding::Insert { .. });
            let expected_key = ed.live_device_insert(target, slot).map(|handle| handle.key());
            let modulation_key = expected_key.or_else(|| if let (DeviceTarget::Track(track), Binding::Instrument { id }) = (target, binding) {
                Some(crate::instrument::instrument_key_for_generation(track, id, generation))
            } else { None });
            let bus = match target {
                DeviceTarget::Track(track) => ed.project().track(track).map(|track| track.name.clone()).unwrap_or_default(),
                DeviceTarget::Master => "主总线".into(),
            };
            let button = |id: &'static str, label: &'static str, action| crate::devices::semantic_click(crate::ui::adw::button(id, label)
                .flat().compact().authority(crate::ui::UiAuthority::for_editor(ed)),
                toolbar_command(editor_entity.downgrade(), native_entity.downgrade(), action));
            let key_editor = editor_entity.clone();
            let root = div().id("builtin-native-editor").role(Role::Group)
                .aria_label(format!("{name} 原生编辑器")).size_full().relative()
                .bg(th.surface).rounded(px(crate::window_chrome::CORNER_RADIUS)).text_color(th.text).font(crate::theme::plugin_ui_font(ed.ui_font.clone()))
                .flex().flex_col().track_focus(&focus)
                .on_key_up(move |event: &gpui::KeyUpEvent, window, cx| {
                    if instrument_window { crate::ui::performance_key::route_key(&keyboard_up,&event.keystroke.key,false,window,cx); }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if window.default_prevented() { return; }
                    let key=event.keystroke.key.as_str();
                    if instrument_window && keyboard_open && !event.keystroke.modifiers.control && !event.keystroke.modifiers.platform && !event.keystroke.modifiers.alt
                        && key_editor.read(cx).interaction.menu().is_none()
                        && crate::ui::performance_key::route_key(&keyboard_down,key,true,window,cx) {
                        window.prevent_default();cx.stop_propagation();return;
                    }
                    if event.keystroke.modifiers.control || event.keystroke.modifiers.platform {
                        if key == "z" {
                            key_editor.update(cx, |ed, cx| {
                                if event.keystroke.modifiers.shift { ed.redo(cx); } else { ed.undo(cx); }
                            });
                            window.prevent_default(); cx.stop_propagation();
                        }
                    } else if key == "escape" {
                        key_editor.update(cx, |ed, cx| {
                            ed.cancel_device_drag_in(window.window_handle(), cx);
                            if ed.interaction.menu().is_some() { ed.close_menu(window, cx); }
                        });
                        cx.stop_propagation();
                    }
                })
                // AdwHeaderBar: start buttons, a centered two-line title, end
                // buttons and a round close button.
                .child(div().flex_none().h(px(crate::windows::HEADER)).px(px(9.)).flex().items_center().gap(px(6.))
                    .rounded_t(px(crate::window_chrome::CORNER_RADIUS)).bg(th.headerbar).border_b_1().border_color(th.shade)
                    .when(is_insert, |header| header
                        .child(button("native-bypass", if bypassed { "启用" } else { "旁通" }, ToolbarAction::Bypass { slot, expected_key, busy }).selected(bypassed)))
                    .child(button("native-generic", if generic { "图形界面" } else { "参数列表" }, ToolbarAction::Generic))
                    .child(self.frame.drag_handle(div()).h_full().flex_1().min_w_0().flex().flex_col().items_center().justify_center()
                        .child(div().max_w_full().truncate().text_size(px(14.)).font_weight(FontWeight::BOLD).child(name.clone()))
                        .child(div().max_w_full().truncate().text_size(px(12.)).text_color(th.text_secondary).child(bus)))
                    .when(instrument_window, |header| header.child(button("native-keyboard", if keyboard_open { "收起键盘" } else { "演奏键盘" }, ToolbarAction::Keyboard).selected(keyboard_open)))
                    .child(button("native-tools", "工具", ToolbarAction::Tools).selected(tools_open))
                    .child(crate::devices::semantic_click(crate::ui::adw::icon_button("native-close", "window-close", "关闭")
                        .compact().authority(crate::ui::UiAuthority::for_editor(ed)),
                        toolbar_command(editor_entity.downgrade(), native_entity.downgrade(), ToolbarAction::Close))))
                .when(tools_open, |root| root.child(div().flex_none().px(px(16.)).py(px(4.)).flex().flex_wrap().items_center().gap(px(6.))
                    .child(button("native-midi-input", "MIDI 输入", ToolbarAction::MidiInput))
                    .child(button("native-midi-stop", "停止 MIDI", ToolbarAction::MidiStop))
                    .child(button("native-instances", "全部实例", ToolbarAction::Instances))
                    .when(modulation_key.is_some() && !generic, |toolbar| toolbar
                        .child(button("native-modulation", "调制", ToolbarAction::Modulation { slot, key: modulation_key })))
                    .child(button("native-zoom-out", "−", ToolbarAction::Zoom(-0.125)).aria_label("缩小插件界面"))
                    .child(div().text_size(px(12.)).child(format!("{:.0}%", zoom * 100.)))
                    .child(button("native-zoom-in", "＋", ToolbarAction::Zoom(0.125)).aria_label("放大插件界面"))
                    .child(button("native-zoom-reset", "100%", ToolbarAction::ZoomReset))
                    .child(button("native-maximize", "铺满", ToolbarAction::Maximize))))
                .child(crate::devices::modulation_source_bar(ed, &editor, target, slot, if generic { None } else { modulation_key }))
                .child(crate::ui::scroll::viewport("native-plugin-scroll", "插件编辑器", "both").flex_1().min_h_0()
                    .p(gpui::rems(12./16.)).child(body))
                .when(instrument_window && keyboard_open, |root| root.child(div().flex_none().px(gpui::rems(12./16.)).pt(gpui::rems(8./16.)).border_t_1().border_color(th.shade)
                    .child(performance_keyboard(&native_entity,&keyboard_scope,crate::ui::UiAuthority::for_editor(ed).with_scope(self.binding.identity()),th))))
                .child(div().flex_none().px(px(16.)).py(px(6.)).text_size(px(12.)).text_color(th.text_secondary)
                    .child(if busy { "正在提交参数…" } else if bypassed { "效果器已旁通" } else { "拖动调节 · Shift 微调 · 点击数值精确输入 · Alt 点击复位" }));
            root.into_any_element()
        })
    }
}

/// Native key geometry; `ui::performance_key` owns press and key-repeat semantics.
fn performance_keyboard(view:&gpui::Entity<NativePluginWindow>,scope:&str,authority:crate::ui::UiAuthority,th:crate::theme::Theme)->gpui::AnyElement {
    let mut keyboard=div().relative().h(gpui::rems(60./16.)).w_full();
    for black_pass in [false,true] {
        let mut white=0usize;
        for note in 48u8..=72 {
            let black=matches!(note%12,1|3|6|8|10);
            if black==black_pass {
                let label=["C","C♯","D","D♯","E","F","F♯","G","G♯","A","A♯","B"][note as usize%12];
                let name=format!("{label}{}",note/12-1);
                let display=if black { String::new() } else { name.clone() };
                let target=view.downgrade();
                let basis=authority.clone();
                let key=crate::ui::performance_key::key(scope,note,name,authority.clone(),false,
                    move |pressed|div().size_full().rounded(gpui::rems(4./16.)).border_1().border_color(th.shade)
                        .bg(if pressed{th.accent}else if black{th.key_black}else{th.key_white})
                        .text_color(if black{th.text_secondary}else{th.text}).cursor_pointer().flex().items_end().justify_center().pb(gpui::rems(4./16.)).text_xs()
                        .child(display.clone()).into_any_element(),
                    move |pressed,cx|{let _=target.update(cx,|view,cx| {
                        let current = view.editor.upgrade().map(|ed| crate::ui::UiAuthority::for_editor(ed.read(cx)).with_scope(view.binding.identity()));
                        if pressed&&(!view.keyboard_open||current.as_ref()!=Some(&basis)){return;}
                        view.note(note,pressed,cx);cx.notify();
                    });});
                keyboard=keyboard.child(div().absolute().top(gpui::rems(0.)).left(gpui::relative((white as f32-if black{0.32}else{0.})/15.))
                    .w(gpui::relative(if black{0.64/15.}else{1./15.})).h(gpui::rems(if black{38./16.}else{60./16.})).child(key));
            }
            if !black{white+=1;}
        }
    }
    div().flex().flex_col().gap(gpui::rems(6./16.)).child(keyboard)
        .child(div().text_xs().text_color(th.text_secondary).child("实时演奏 · 点击琴键或使用 A W S E D F T G Y H U J K")).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Entity, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, TestAppContext, WindowHandle, point};

    fn native_windows(cx: &mut TestAppContext, count: usize) -> (WindowHandle<Editor>, Entity<Editor>, Vec<Entity<NativePluginWindow>>) {
        let main = cx.open_window(gpui::size(px(1300.0), px(900.0)), |window, cx| {
            let mut project = crate::native_test_support::instrument_project();
            if count > 1 {
                project.tracks[1].unknown.insert(verdant_domain::model::INSTRUMENT_KEY.into(),
                    crate::instrument::synth_spec(&verdant_plugins::builtin_dsp::SynthParams::default(), "test"));
            }
            let mut editor = Editor::for_native_test(project, window, cx);
            editor.needs_fit = false;
            editor
        });
        let editor = main.update(cx, |ed, _, cx| {
            let tracks: Vec<_> = ed.project().tracks.iter().take(count).map(|track| track.id.clone()).collect();
            for track in tracks { ed.open_builtin_instrument_editor(&track, cx); }
            cx.entity()
        }).unwrap();
        cx.run_until_parked();
        let windows: Vec<_> = main.update(cx, |ed, window, _| { window.activate_window(); ed.inner_windows.views() }).unwrap();
        assert_eq!(windows.len(), count);
        crate::native_test_support::frames(main, cx);
        (main, editor, windows)
    }

    fn gain_knob_center(window: &Window, cx: &gpui::App) -> gpui::Point<gpui::Pixels> {
        crate::ui::knob::test_knob_bounds(window, "音量", cx)
            .expect("production native window's gain knob bounds")
            .center()
    }

    fn hold_knob(editor: &Entity<Editor>, window: &mut Window, cx: &mut gpui::App) -> (std::rc::Rc<crate::ui::knob::Contact>, gpui::Point<gpui::Pixels>) {
        let start = gain_knob_center(window, cx);
        window.dispatch_event(gpui::PlatformInput::MouseDown(MouseDownEvent {
            position: start, button: MouseButton::Left, ..Default::default()
        }), cx);
        window.dispatch_event(gpui::PlatformInput::MouseMove(MouseMoveEvent {
            position: start + point(px(0.0), px(-36.0)), pressed_button: Some(MouseButton::Left), ..Default::default()
        }), cx);
        let contact = editor.read(cx).active_control_contact().expect("knob contact active");
        assert!(contact.is_active());
        (contact, start)
    }

    fn release_knob(start: gpui::Point<gpui::Pixels>, window: &mut Window, cx: &mut gpui::App) {
        window.dispatch_event(gpui::PlatformInput::MouseUp(MouseUpEvent {
            position: start + point(px(0.0), px(-36.0)), button: MouseButton::Left, ..Default::default()
        }), cx);
    }

    #[gpui::test]
    fn toolbar_close_cancels_a_held_knob_before_detach_and_late_up(cx: &mut TestAppContext) {
        let (main, editor, windows) = native_windows(cx, 1);
        let native = windows[0].clone();
        cx.update_window(main.into(), |_, window, cx| {
            let (contact, start) = hold_knob(&editor, window, cx);
            let view = native.clone();
            toolbar_command(editor.downgrade(), view.downgrade(), ToolbarAction::Close)(None, window, cx);
            assert!(!contact.is_active());
            assert!(!editor.read(cx).has_control_contact());
            assert_eq!(editor.read(cx).revision().get(), 0);
            release_knob(start, window, cx);
            assert_eq!(editor.read(cx).revision().get(), 0);
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        main.update(cx, |ed, _, _| assert_eq!(ed.revision().get(), 0)).unwrap();
    }

    #[gpui::test]
    fn toolbar_layout_toggles_cancel_the_owned_preview_before_redraw(cx: &mut TestAppContext) {
        let (main, editor, windows) = native_windows(cx, 1);
        let native = windows[0].clone();
        for action in [ToolbarAction::Tools, ToolbarAction::Keyboard] {
            cx.update_window(main.into(), |_, window, cx| {
                let view = native.clone();
                let focus = view.read(cx).focus.clone();
                window.focus(&focus, cx);
            }).unwrap();
            crate::native_test_support::frames(main, cx);
            cx.update_window(main.into(), |_, window, cx| {
                window.dispatch_event(gpui::PlatformInput::KeyDown(KeyDownEvent {
                    keystroke: gpui::Keystroke::parse("a").unwrap(), is_held: false, prefer_character_input: false,
                }), cx);
            }).unwrap();
            cx.run_until_parked();
            native.read_with(cx, |view, _| assert!(view.held_notes.contains(&60)));
            cx.update_window(main.into(), |_, window, cx| {
                let (contact, start) = hold_knob(&editor, window, cx);
                let view = native.clone();
                if matches!(action, ToolbarAction::Keyboard) {
                    assert!(view.read(cx).held_notes.contains(&60), "a performance note is still held before hiding its keyboard");
                    window.dispatch_event(gpui::PlatformInput::KeyDown(KeyDownEvent {
                        keystroke: gpui::Keystroke::parse("s").unwrap(), is_held: false, prefer_character_input: false,
                    }), cx);
                    assert!(crate::ui::performance_key::pressed(&format!("native-keyboard-{:?}", view.entity_id()), 62, window, cx),
                        "the native key owns the second press before audio delivery");
                    assert!(!view.read(cx).held_notes.contains(&62), "audio delivery is still deferred");
                }
                let before = { let view = view.read(cx); (view.tools_open, view.keyboard_open) };
                toolbar_command(editor.downgrade(), view.downgrade(), action)(None, window, cx);
                let after = { let view = view.read(cx); (view.tools_open, view.keyboard_open) };
                match action {
                    ToolbarAction::Tools => {
                        assert_eq!(after, (!before.0, before.1));
                        assert!(view.read(cx).held_notes.contains(&60), "opening tools preserves held performance notes");
                    }
                    ToolbarAction::Keyboard => {
                        assert_eq!(after, (before.0, !before.1));
                        let view = view.read(cx);
                        assert!(view.held_notes.is_empty());
                        assert!(!view.preview_started);
                    }
                    _ => unreachable!(),
                }
                assert!(!contact.is_active());
                assert!(!editor.read(cx).has_control_contact());
                release_knob(start, window, cx);
                assert_eq!(editor.read(cx).revision().get(), 0, "layout commands cannot commit a held preview");
                for key in if matches!(action, ToolbarAction::Keyboard) { &["a", "s"][..] } else { &["a"][..] } {
                    window.dispatch_event(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent {
                        keystroke: gpui::Keystroke::parse(key).unwrap(),
                    }), cx);
                }
            }).unwrap();
            crate::native_test_support::frames(main, cx);
        }
        native.read_with(cx, |view, _| {
            assert!(view.held_notes.is_empty(), "queued note work cannot restart the hidden keyboard");
        });
        cx.update_window(main.into(), |_, window, cx| {
            let (_contact, start) = hold_knob(&editor, window, cx);
            release_knob(start, window, cx);
            assert_eq!(editor.read(cx).revision().get(), 1, "a fresh lease remains usable after both layout changes");
        }).unwrap();
    }

    #[gpui::test]
    fn toolbar_activation_cancels_the_drag_and_preserves_a_replacement(cx: &mut TestAppContext) {
        let (main, editor, windows) = native_windows(cx, 1);
        let native = windows[0].clone();
        let (replacement_contact, new_start) = cx.update_window(main.into(), |_, window, cx| {
            let (contact, old_start) = hold_knob(&editor, window, cx);
            let target = native.read(cx).target.clone();
            let track = target.track_id().unwrap();
            let key = crate::instrument::instrument_key_for_generation(track, verdant_plugins::builtin_dsp::SYNTH_ID, editor.read(cx).document_generation);
            toolbar_command(editor.downgrade(), native.downgrade(), ToolbarAction::Modulation {
                slot: crate::instrument::INSTRUMENT_SLOT, key: Some(key),
            })(None, window, cx);
            assert!(!contact.is_active());
            release_knob(old_start, window, cx);
            assert_eq!(editor.read(cx).revision().get(), 0);
            hold_knob(&editor, window, cx)
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        cx.update_window(main.into(), |_, window, cx| {
            assert!(replacement_contact.is_active());
            assert!(editor.read(cx).has_control_contact());
            release_knob(new_start, window, cx);
            assert_eq!(editor.read(cx).revision().get(), 1, "only the replacement drag commits");
            assert!(!editor.read(cx).has_control_contact());
        }).unwrap();
    }

    #[gpui::test]
    fn inner_windows_move_resize_rise_and_give_the_keyboard_back(cx: &mut TestAppContext) {
        let (main, _editor, windows) = native_windows(cx, 2);
        let placed = |cx: &mut TestAppContext| main.update(cx, |ed, _, _| ed.inner_windows.placed()).unwrap();
        let drag = |from: gpui::Point<gpui::Pixels>, to: gpui::Point<gpui::Pixels>, cx: &mut TestAppContext| {
            for event in [
                gpui::PlatformInput::MouseDown(MouseDownEvent { position: from, button: MouseButton::Left, click_count: 1, ..Default::default() }),
                gpui::PlatformInput::MouseMove(MouseMoveEvent { position: to, pressed_button: Some(MouseButton::Left), ..Default::default() }),
                gpui::PlatformInput::MouseUp(MouseUpEvent { position: to, button: MouseButton::Left, ..Default::default() }),
            ] {
                cx.update_window(main.into(), |_, window, cx| window.dispatch_event(event, cx)).unwrap();
                crate::native_test_support::frames(main, cx);
            }
        };
        let before = placed(cx);
        let (back, front) = (before[0].clone(), before[1].clone());
        // The title moves the front window.
        let title = point(front.1.center().x, front.1.top() + px(20.));
        drag(title, title + point(px(-40.), px(30.)), cx);
        let moved = placed(cx)[1].clone();
        assert_eq!((moved.0.clone(), moved.1.origin, moved.1.size), (front.0.clone(), front.1.origin + point(px(-40.), px(30.)), front.1.size));
        // Its bottom right corner resizes it, not below its smallest size.
        drag(moved.1.bottom_right() - point(px(2.), px(2.)), moved.1.origin, cx);
        let small = placed(cx)[1].clone();
        assert_eq!((small.1.origin, small.1.size), (moved.1.origin, gpui::size(px(400.), px(300.))));
        // A press on the window behind brings it to the front.
        let title = point(back.1.right() - px(200.), back.1.top() + px(20.));
        drag(title, title, cx);
        assert_eq!(placed(cx)[1].0, back.0);
        // Closing the last one returns the keyboard to the workspace.
        for view in &windows {
            cx.update_window(main.into(), |_, window, cx| view.update(cx, |view, cx| view.toolbar_action(ToolbarAction::Close, window, cx))).unwrap();
            crate::native_test_support::frames(main, cx);
        }
        assert!(placed(cx).is_empty());
        main.update(cx, |_, window, cx| assert!(window.focused(cx).is_some())).unwrap();
    }

    #[gpui::test]
    fn repeated_keypresses_without_held_flag_schedule_only_one_note(cx: &mut TestAppContext) {
        let (main, _, windows) = native_windows(cx, 1);
        let native = windows[0].clone();
        cx.update_window(main.into(), |_, window, cx| {
            let view = native.clone();
            window.focus(&view.read(cx).focus.clone(), cx);
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        for _ in 0..2 {
            cx.update_window(main.into(), |_, window, cx| {
                let scope = format!("native-keyboard-{:?}", native.clone().entity_id());
                for _ in 0..100 {
                    window.dispatch_event(gpui::PlatformInput::KeyDown(KeyDownEvent {
                        keystroke: gpui::Keystroke::parse("a").unwrap(), is_held: false, prefer_character_input: false,
                    }), cx);
                }
                assert!(crate::ui::performance_key::pressed(&scope, 60, window, cx));
            }).unwrap();
            crate::native_test_support::frames(main, cx);
            native.read_with(cx, |view, _| assert_eq!(view.held_notes.iter().copied().collect::<Vec<_>>(), vec![60]));
        }
        cx.update_window(main.into(), |_, window, cx| {
            window.dispatch_event(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke: gpui::Keystroke::parse("a").unwrap() }), cx);
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        native.read_with(cx, |view, _| assert!(view.held_notes.is_empty()));
        cx.update_window(main.into(), |_, window, cx| {
            window.dispatch_event(gpui::PlatformInput::KeyDown(KeyDownEvent {
                keystroke: gpui::Keystroke::parse("a").unwrap(), is_held: false, prefer_character_input: false,
            }), cx);
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        native.read_with(cx, |view, _| assert!(view.held_notes.contains(&60), "a new physical press is admitted after release"));
    }

    #[gpui::test]
    fn early_key_release_or_keyboard_close_cancels_the_deferred_note(cx: &mut TestAppContext) {
        let (main, editor, windows) = native_windows(cx, 1);
        let native = windows[0].clone();
        cx.update_window(main.into(), |_, window, cx| {
            let view = native.clone();
            window.focus(&view.read(cx).focus.clone(), cx);
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        cx.update_window(main.into(), |_, window, cx| {
            let scope = format!("native-keyboard-{:?}", native.clone().entity_id());
            let key = gpui::Keystroke::parse("a").unwrap();
            window.dispatch_event(gpui::PlatformInput::KeyDown(KeyDownEvent { keystroke: key.clone(), is_held: false, prefer_character_input: false }), cx);
            window.dispatch_event(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke: key }), cx);
            assert!(!crate::ui::performance_key::pressed(&scope, 60, window, cx));
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        native.read_with(cx, |view, _| assert!(view.held_notes.is_empty(), "release before delivery cannot start a note"));
        cx.update_window(main.into(), |_, window, cx| {
            let scope = format!("native-keyboard-{:?}", native.clone().entity_id());
            for key in ["a", "s"] {
                window.dispatch_event(gpui::PlatformInput::KeyDown(KeyDownEvent {
                    keystroke: gpui::Keystroke::parse(key).unwrap(), is_held: false, prefer_character_input: false,
                }), cx);
            }
            assert!(crate::ui::performance_key::pressed(&scope, 60, window, cx));
            assert!(crate::ui::performance_key::pressed(&scope, 62, window, cx));
            let view = native.clone();
            assert!(view.read(cx).held_notes.is_empty(), "both admissions precede deferred delivery");
            toolbar_command(editor.downgrade(), view.downgrade(), ToolbarAction::Keyboard)(None, window, cx);
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        native.read_with(cx, |view, _| {
            assert!(!view.keyboard_open);
            assert!(view.held_notes.is_empty(), "queued input cannot restart the closed keyboard");
            assert!(!view.preview_started);
        });
    }

    #[gpui::test]
    fn window_deactivation_cancels_authored_typing_and_releases_audio(cx: &mut TestAppContext) {
        let (main, _, windows) = native_windows(cx, 1);
        let native = windows[0].clone();
        cx.update_window(main.into(), |_, window, cx| {
            window.activate_window();
            let view = native.clone();
            window.focus(&view.read(cx).focus.clone(), cx);
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        let scope = cx.update_window(main.into(), |_, window, cx| {
            assert!(window.is_window_active());
            window.dispatch_event(gpui::PlatformInput::KeyDown(KeyDownEvent {
                keystroke: gpui::Keystroke::parse("a").unwrap(), is_held: false, prefer_character_input: false,
            }), cx);
            format!("native-keyboard-{:?}", native.clone().entity_id())
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        native.read_with(cx, |view, _| assert!(view.held_notes.contains(&60)));
        gpui::VisualTestContext::from_window(main.into(), cx).deactivate_window();
        crate::native_test_support::frames(main, cx);
        cx.update_window(main.into(), |_, window, cx| {
            let view = native.read(cx);
            assert!(!window.is_window_active());
            assert!(view.keyboard_open, "window loss does not hide the keyboard");
            assert!(view.held_notes.is_empty());
            assert!(!view.preview_started);
            assert!(!crate::ui::performance_key::pressed(&scope, 60, window, cx), "typing cannot outlive active window scope");
        }).unwrap();
        cx.update_window(main.into(), |_, window, cx| {
            window.activate_window();
            let view = native.clone();
            window.focus(&view.read(cx).focus.clone(), cx);
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        cx.update_window(main.into(), |_, window, cx| {
            window.dispatch_event(gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke: gpui::Keystroke::parse("a").unwrap() }), cx);
            window.dispatch_event(gpui::PlatformInput::KeyDown(KeyDownEvent {
                keystroke: gpui::Keystroke::parse("a").unwrap(), is_held: false, prefer_character_input: false,
            }), cx);
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        native.read_with(cx, |view, _| assert!(view.held_notes.contains(&60), "reactivation accepts a fresh physical press"));
    }

    #[gpui::test]
    fn keyboard_scope_retirement_prevents_queued_note_on(cx: &mut TestAppContext) {
        let (main, _, windows) = native_windows(cx, 1);
        let native = windows[0].clone();
        cx.update_window(main.into(), |_, window, cx| {
            let view = native.clone();
            window.focus(&view.read(cx).focus.clone(), cx);
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        cx.update_window(main.into(), |_, window, cx| {
            let view = native.clone();
            let scope = format!("native-keyboard-{:?}", view.entity_id());
            window.dispatch_event(gpui::PlatformInput::KeyDown(KeyDownEvent {
                keystroke: gpui::Keystroke::parse("s").unwrap(), is_held: false, prefer_character_input: false,
            }), cx);
            assert!(crate::ui::performance_key::pressed(&scope, 62, window, cx));
            assert!(view.read(cx).held_notes.is_empty(), "audio delivery is still pending");
            view.update(cx, |view, cx| view.cancel_keyboard_input(window, cx));
            assert!(view.read(cx).keyboard_open, "this case cannot rely on the hidden-keyboard guard");
            assert!(!crate::ui::performance_key::pressed(&scope, 62, window, cx));
        }).unwrap();
        crate::native_test_support::frames(main, cx);
        native.read_with(cx, |view, _| {
            assert!(view.held_notes.is_empty(), "a retired key cannot deliver a late note-on");
            assert!(!view.preview_started);
        });
    }

    #[test]
    fn editor_follows_instance_after_reorder_and_cannot_alias_replacement() {
        let a = InsertSpec::new("builtin", "verdant.builtin.eq", "EQ", "");
        let b = InsertSpec::new("builtin", "verdant.builtin.eq", "EQ", "");
        assert_eq!(instance_slot(&[a.clone(), b.clone()], &a.instance_id), Some(0));
        assert_eq!(instance_slot(&[b.clone(), a.clone()], &a.instance_id), Some(1));
        assert_eq!(instance_slot(&[b], &a.instance_id), None);
    }

    #[test]
    fn ambiguous_legacy_identity_requires_a_live_instance_key() {
        let mut a = InsertSpec::new("builtin", "verdant.builtin.eq", "EQ", "");
        a.instance_id.clear();
        assert_eq!(instance_slot(&[a.clone()], ""), None);
        a.instance_id = "legacy-duplicate".into();
        assert_eq!(instance_slot(&[a.clone(), a.clone()], &a.instance_id), None);
        let binding = |key| Binding::Insert { instance: None, key: verdant_plugins::InsertKey(key), id: a.id.clone() };
        assert_ne!(binding(1).identity(), binding(2).identity());
    }
}
