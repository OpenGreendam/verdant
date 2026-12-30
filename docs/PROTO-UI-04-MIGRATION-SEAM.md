# Proto-UI 0.4 Migration Seam for Verdant Wave 2

Status: Research & interface specification (`Proto-UI/Proto-UI` `main` @ `8d7039de` vs Verdant `frontend/proto-ui` 0.3 pin `710a90df`).  
Target consumers: Wave 2 UI refactor in `frontend/crates/verdant-app/src/ui/`.

---

## 1. Executive Summary

Verdant's current `frontend/proto-ui/` integration pins Proto-UI 0.3 (`710a90df`), which lowers 12 `gpui-source-v1` widgets and 2 `rust-data-v1` planners through a dynamic `serde_json::Value` bridge (`NativeSnapshot`, `call(method, vec![Value])`, `state(name)`) and a `Value::Function` / JSON-schema interpreter layer (`crates/verdant-app/src/proto_*.rs`).

Proto-UI 0.4 (`Proto-UI/Proto-UI` `main` @ `8d7039de`, Waves 1–6C) replaces that dynamic interpreter architecture with a statically typed, compiler-checked `ComponentIR` (version 5) and a native Rust AST generator (`packages/compiler/targets/gpui/`) backed by `proto-ui-gpui-support` (`0.4.0`).

However, inspecting `Proto-UI/Proto-UI` @ `8d7039de` directly shows an important split:

1. **Compiler IR + Web targets (Waves 1–6C)** already lower the full 0.4 surface (observers, controlled policies, portable traits, anatomy, native controls, owned timers, commit-stamped geometry/scroll/axis, portaled overlays/focus scopes, preferences, and material feedback).
2. **GPUI Rust codegen (`packages/compiler/targets/gpui/`)** at `8d7039de` natively emits typed Rust components for pure/action state transactions, reentrancy queuing, `ContextScope`, `View::Child` composition, `owned_tasks` + `--extern` async Rust calls, style tokens, and `Button`/`Div`/`Text` trees—while explicitly gating unlowered features (input `connections`, `observers`, `unmounted`, dynamic `controlled`, `traits`, `anatomy`, `native_control`, `owned delay`, `presentation` overlays/focus scopes/scroll/axis/material) with structured `backend-missing` (`host-lowering`) diagnostics.
3. **DAW-specific capabilities** (multi-touch / stylus drag leases, musical coordinates, audio/DSP curve painting, and SPSC real-time preview) remain host responsibilities outside Proto-UI 0.4's scope.

Consequently, Wave 2 (`verdant-app/src/ui/`) should build **clean, typed native GPUI controls** behind a strict `Props / Projection / Event / Authority` seam modeled directly on Proto-UI 0.4's generated Rust boundary. That removes the 0.3 JSON interpreter overhead immediately while allowing individual controls to swap in Proto-UI 0.4 generated entities piecemeal once GPUI lowering parity lands.

---

## 2. What Proto-UI 0.4 (`8d7039de`) Lowers Natively

### 2.1 Architecture: Eliminating the `Value::Function` Dynamic Interpreter

- **Typed Wire & Static Rust AST (`packages/compiler/src/targets/gpui.ts` + `packages/compiler/targets/gpui/`)**:
  - `emitGpui` runs `lower(authored, TARGETS.gpui, { forms: ['structured-bodies', 'inline-expressions', 'resolved-segments'] })` and pipes `wireVersion: 1` `ComponentIR` v5 JSON into the Rust generator binary (`syn` + `quote` + `prettyplease`), emitting ordinary Rust modules.
  - Generated applications never link the generator, never ship JS, and never interpret `Value::Function` closures or untyped `serde_json::Value` prop/state bags at runtime.
  - All data types (`Data::Record`, `Data::Tagged`, `Data::Presence`, `Data::TextLiteral`, `Data::TextList`) lower to native Rust `struct`s, `enum`s, `Option<T>`, and `Vec<String>` (`native_data.rs`) with generated bitwise-safe `f64` NaN-aware equality (`differs`).

### 2.2 `proto-ui-gpui-support` (`0.4.0`)

Located at `packages/compiler/support/gpui/`. The Cargo feature below was removed upstream when it moved to GPUI 0.3.0, and Verdant no longer sets it:
- `gpui-blanket-into-element`: must be enabled for GPUI forks (such as Verdant's pinned `cyjin-yl/z3rm@28f0728`) that already provide `impl<T: Element> IntoElement for T`.

Core primitives provided by `proto-ui-gpui-support`:
- **Transactional state commits (`PendingWrite<'a, T>`, `ActionOutcome`, `SegmentFailure`)**: Actions stage writes in `PendingWrite`, commit atomically only if the segment succeeds, and roll back automatically on failure without mutating published fields.
- **Reentrancy & ordered delivery (`PublicationQueue<A>`, `publish_action`, `dispatch_action`, `with_owner`)**: Prevents nested GPUI `cx.emit` / listener callbacks from corrupting an in-flight commit by deferring re-entrant dispatches onto `PublicationQueue` and releasing dropped native closures safely outside `App` borrows (`release_after_update`).
- **Typed Context (`context::{NominalKey, Provider}`)**: Generates marker ZSTs implementing `NominalKey<Value = T>` and `ContextScope` with pointer-equality style resolvers (`resolve_token: Rc<dyn Fn(&str, &mut StyleRefinement)>`).
- **Owned async tasks (`owned_tasks::{TaskOperation, TaskStep, TaskPolicy, TaskOutcome}`, `declared_task`)**: Supports `TaskPolicy::{Latest, Parallel, Serial}` with automatic cancellation (`Withdrawal::Cancel`) on supersession or entity retirement, plus `--extern` Rust function pointers (`fn(Args..., &mut AsyncApp) -> TaskOperation<R>`).
- **Control availability (`button_availability`)**: Applies disabled/accessible button state cleanly on `Div` shells.

### 2.3 Exact GPUI Lowering Matrix at `8d7039de`

| Area | IR / Web (Waves 1–6C) | GPUI Target (`targets/gpui/` @ `8d7039de`) |
| --- | --- | --- |
| Typed props, state, captures, derived pure fns, records/tagged enums | Lowered (Wave 1) | **Natively lowered** (`<Name>Props`, `<Name>Projection`, `differs`) |
| Synchronous actions, `PendingWrite`, `PublicationQueue`, typed `cx.emit` signals | Lowered (Wave 1) | **Natively lowered** (`<Name>Signal`, `<Name>Command`, `ActionOutcome`) |
| Nominal `Context` provide/consume, `View::Child` composition (string keys) | Lowered (Wave 1–2) | **Natively lowered** (`ContextScope`, `MissingContext`, `child_N`) |
| Async `Task` policies (`Latest`/`Parallel`/`Serial`) & `--extern` Rust bindings | Lowered (Wave 1–2) | **Natively lowered** (`owned_tasks`, `--extern NAME PATH`) |
| Static element tree (`div`, `span`, `i`, `section`, `button`), `Text`, `resolve_token`, `with_appearance`/`set_appearance`, `on_click`, `aria_label`, `Role::Button` | Lowered (Wave 1–3) | **Natively lowered** (`view.rs`, `button_availability`) |
| Input `connections` (`pointer.*`, `key.down`/`up`, `press.*`) & `preventDefault` | Lowered (Wave 2–3, Web) | Checked in IR; emits `host-lowering` |
| `def.observe` (`observers`), `onUnmounted`, dynamic `controlled` inputs | Lowered (Wave 2–3, Web) | Checked in IR; emits `host-lowering` |
| Portable traits (`asFocusable`, `asAccessible`, `asTrigger`, `asControlLabel`, `defineAsHook`, `def.rule`, `tw`), SVG factories, `enum` `options` | Lowered (Wave 2–3, Web) | Checked in IR; emits `host-lowering` |
| Typed `anatomy` & ordered part commands, `text.fold` / `text.contains` | Lowered (Wave 4, Web) | Checked in IR; emits `host-lowering` |
| Native controls (`text-control`, `image-view`, `file-picker`), `delay` timers, `Date.now()` (`ClockNow`) | Lowered (Wave 5, Web) | Checked in IR; emits `host-lowering` |
| Commit-stamped `geometry`, `scroll`, `window`, `axis`, portaled `overlay` / `positioning` / `focusScope` / `boundary` / `presence` | Lowered (Wave 6A–6B, Web) | Checked in IR; emits `host-lowering` |
| `def.meta.preference` & `def.view.material` (`liquid-glass`, `adaptive-blur`, `MaterialSample`) | Lowered (Wave 6C, Web) | Checked in IR; emits `host-lowering` |

---

## 3. Remaining Gaps for a Full DAW (Verdant)

Even after Proto-UI 0.4 GPUI lowering reaches parity with Waves 1–6C, a desktop/tablet DAW still requires capabilities outside Proto-UI's declarative UI boundary:

1. **GPUI Host-Lowering Backlog (in-progress upstream)**:
   - Portaled overlays (`overlay`, `positioning`, `focusScope`, `boundary`) for context menus, modal dialogs, and parameter popovers.
   - Native text input (`text-control`) bridging GPUI `InputHandler` / UTF-16 selections / IME composition (critical on Android via `gpui_android`).
   - Virtualized `scroll` + `window` binding existing `gpui::ScrollHandle` instances (preset lists, track/note tables, history).
   - Keyboard & pointer `connections` (`key.down`/`up`, `preventDefault`), `observers`, `unmounted`, and `owned delay` timers.
2. **Pointer Capture, Touch Arena, and Drag Leases**:
   - Proto-UI 0.4 `axis` gestures measure single-root pan deltas, whereas Verdant's knobs, faders, splitters, and modulation sources require **monotonic drag leases** bound to `(window_id, hitbox, document_generation)` so late cancel/up events from an old interaction can never clobber a replacement drag.
   - Tablet touch editing requires GPUI's portable `PlatformInput::Touch` arena (`TouchId` contacts, pinch/pan disambiguation) without spoofing mouse capture.
3. **Musical Gesture Planners & Continuous Editing**:
   - Domain-specific state machines (`note-gesture-planner`, `control-gesture-planner`) for piano-roll draw/select/move/resize/erase/pitch-draw, scrubbable numeric fields (Shift fine-step, Alt/double-click reset), and virtual performance keys with polyphonic note-on/note-off release on unmount/cancel.
4. **Musical Coordinates & High-Density GPU Canvas Painting**:
   - Beat/tick/PPQ snapping, sample-accurate audio timeline rulers, MIDI note pitch/cent F0 overlays, automation/phoneme curves, and EQ/compressor transfer curves painted directly via `gpui::canvas` / `polyline` / `quad`.
5. **Document Authority & Real-Time Audio Isolation**:
   - `ProjectStore` revision/generation checks (`UiAuthority`), undo/redo journal transactions, and real-time audio SPSC preview vs committed parameter state remain strictly in Rust domain crates (`verdant-domain`, `verdant-audio`, `verdant-app`).
6. **Platform & Native Hosting Integration**:
   - Android SAF (`content://`) document streams, soft keyboard IME, and keep-screen-on (`gpui_android`), plus desktop external plugin windows (VST3/CLAP/AU).

---

## 4. Wave 2 Rust UI Seam (`verdant-app/src/ui/`)

Wave 2 removes the Proto-UI 0.3 JSON-interpreter crates (`proto_*.rs`, `frontend/proto-ui/generated/*`) and implements Verdant's UI controls natively in `verdant-app/src/ui/`. To allow future drop-in replacement by Proto-UI 0.4 generated components without touching domain views (`editor.rs`, `roll.rs`, `arrange.rs`, `mixer.rs`, `devices/`, `dialogs.rs`), every control family in `verdant-app/src/ui/` should adhere to the following seam.

### 4.1 Design Rules for the Seam

1. **Plain typed structs, never `serde_json::Value`**: Props, projections, and emitted events are plain Rust structs/enums (`Clone + Debug + PartialEq`), matching the exact shape emitted by Proto-UI 0.4's `native_data.rs` and `component.rs`.
2. **Stale-callback protection (`UiAuthority`)**: Every mutable domain callback carries or validates an authority token (`project_id`, `document_generation`, `revision`) before writing to `Editor` / `ProjectStore`, matching Proto-UI's commit-stamped lease checks.
3. **Unidirectional Props-down / Events-up**: Native controls own transient interaction state (hover, active press, scrub delta, IME composition, local focus) and emit typed domain requests (`Action`, `Change`, `Commit`, `Cancel`)—never mutating `Editor` directly inside a widget's internal mouse/key handler.
4. **Composable slot & style hooks**: Custom Adwaita/DAW styling enters via a typed `StyleRefinement` / `appearance` hook (`Fn(&Projection, &mut StyleRefinement)`), matching Proto-UI 0.4's `with_appearance` / `set_appearance` signature.
5. **Swappable backing**: Each control module exposes a thin public wrapper (`pub(crate) struct ...`) whose constructor/builder takes `Props` + callbacks and implements `IntoElement` (or returns `Entity<Control>`). In Wave 2, the backing implementation is native GPUI; in Wave 3+, the backing field can be replaced with `Entity<Generated04Component>` inside that single module.

### 4.2 Core Seam Module (`verdant-app/src/ui/mod.rs`)

```rust
use gpui::{
    AnyElement, App, Bounds, Entity, FocusHandle, IntoElement, KeyDownEvent, Modifiers, Pixels,
    Point, SharedString, StyleRefinement, Window,
};
use std::{ops::Range, rc::Rc};

/// Monotonic document & selection authority checked before a UI event commits to domain state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UiAuthority {
    pub project_id: SharedString,
    pub document_generation: u64,
    pub revision: SharedString,
}

/// Origin metadata preserved for command routing and accessibility parity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ActivationOrigin {
    Pointer,
    Keyboard,
    Assistive,
    Programmatic,
}

#[derive(Clone, Debug)]
pub(crate) struct Activation {
    pub origin: ActivationOrigin,
    pub selected: bool,
    pub position: Option<Point<Pixels>>,
    pub modifiers: Modifiers,
}

/// Appearance refinement hook matching Proto-UI 0.4's `with_appearance` / `set_appearance`.
pub(crate) type AppearanceHook<Proj> = Rc<dyn Fn(&Proj, &mut StyleRefinement)>;

/// Common seam for stateful UI components backed either by a Wave 2 native GPUI
/// implementation or a future Proto-UI 0.4 generated entity.
pub(crate) trait UiControl<Props, Proj, Event>: Sized {
    fn mount(props: Props, window: &mut Window, cx: &mut App) -> Entity<Self>;
    fn update_props(&mut self, props: Props, window: &mut Window, cx: &mut gpui::Context<Self>);
    fn projection(&self) -> Proj;
    fn focus_handle(&self, cx: &App) -> FocusHandle;
    fn on_event(
        &mut self,
        handler: impl Fn(Event, &mut Window, &mut gpui::Context<Self>) + 'static,
    );
}
```

### 4.3 Per-Family Control Contracts (`verdant-app/src/ui/*.rs`)

1. **Action / Toggle / Tab Controls (`ui/action.rs`)** — replaces `proto_controls.rs` (`action-control`, `collection-control`):
   - `ActionProps`: `{ id: ElementId, label: SharedString, description: SharedString, role: gpui::Role, selected: bool, selectable: bool, disabled: bool, expanded: Option<bool>, tab_stop: bool, authority: UiAuthority }`
   - `ActionProjection`: `{ pressed: bool, focused: bool, selected: bool, disabled: bool }`
   - `ActionEvent`: `Activated(Activation) | ContextMenu(Activation) | Navigate(usize) | Submit`
   - Swaps cleanly to Proto-UI 0.4 `Button` / `Toggle` / `Tabs` once `traits` (`asFocusable`, `asAccessible`, `asTrigger`) lower on GPUI.

2. **Continuous / Knob / Fader Controls (`ui/continuous.rs`)** — replaces `proto_knob.rs`, `proto_scalar.rs`, `control-gesture-planner`:
   - `ContinuousProps`: `{ id: ElementId, label: SharedString, value: f64, default_value: f64, min: f64, max: f64, step_count: u32, disabled: bool, unit: SharedString, authority: UiAuthority }`
   - `ContinuousProjection`: `{ normalized: f64, dragging: bool, focused: bool, disabled: bool }`
   - `ContinuousEvent`: `Preview(f64) | Commit { value: f64, origin_value: f64 } | Cancel { restore: f64 }`
   - Keeps `MoveGestureLease` + touch arena + `Preview` vs `Commit` split in Rust even if outer focus/a11y shell is generated later.

3. **Text & Numeric Entry (`ui/text_field.rs`)** — replaces `proto_text.rs`, `text-field`:
   - `TextFieldProps`: `{ id: ElementId, label: SharedString, value: SharedString, placeholder: SharedString, read_only: bool, disabled: bool, multiline: bool, numeric: Option<NumericSpec>, authority: UiAuthority }`
   - `TextFieldProjection`: `{ value: SharedString, composing: bool, selection_utf16: Range<usize>, focused: bool }`
   - `TextFieldEvent`: `Changed { value: String, composing: bool } | Submit(String) | Cancel | Advance { value: String, forward: bool } | Blur(String)`
   - Directly exercises GPUI `InputHandler` (and `gpui_android` IME bridge on Android). Swaps to Proto-UI 0.4 `text-control` when GPUI lowers `native_control`.

4. **Overlays, Popovers & Drawers (`ui/overlay.rs`)** — replaces `proto_overlay.rs`, `overlay-control`:
   - `OverlayProps`: `{ id: ElementId, open: bool, anchor: Option<Bounds<Pixels>>, placement: OverlayPlacement, trap_focus: bool, close_on_escape: bool, close_on_outside_press: bool, authority: UiAuthority }`
   - `OverlayEvent`: `DismissRequested(DismissReason) | Response(usize) | FocusRestored`
   - Wave 2 handles portal rendering, focus trap, and Escape dismissal natively in GPUI; future 0.4 swaps in compiled `overlay` + `focusScope` + `boundary` + `positioning`.

5. **Scroll & Virtualized Lists (`ui/scroll.rs`)** — replaces `proto_scroll.rs`, `scroll-region`:
   - `ScrollProps`: `{ id: ElementId, handle: gpui::ScrollHandle, axis: ScrollAxis, preserve_anchor: bool }`
   - `ScrollProjection`: `{ offset: Point<Pixels>, viewport_ratio: f32, at_start: bool, at_end: bool }`
   - Binds existing `gpui::ScrollHandle` directly so virtualized tables never wrap an empty outer scroll container.

6. **Drag-and-Drop Modulation / Routing (`ui/drag.rs`)** — replaces `proto_drag.rs`, `drag-source`:
   - `DragSourceProps<P>`: `{ id: ElementId, payload: P, disabled: bool, authority: UiAuthority }`
   - `DragLease`: `{ token: u64, generation: u64 }` — monotonic lease validated on drop/cancel so stale drags cannot commit or clear active drags.

7. **Musical Gesture Surfaces (`ui/gesture_surface.rs`)** — replaces `proto_roll.rs`, `proto_editor_surface.rs`, `proto_performance_key.rs`:
   - Remains permanent native Rust (`gpui::canvas` + `MoveGestureLease` + GPUI `TouchEvent` arena) because musical hit-testing (ticks, MIDI pitch, cents, F0 curves) and polyphonic performance keys are DAW-domain semantics outside Proto-UI 0.4.

---

## 5. Recommended Wave 2 Migration Sequence

1. **Introduce `verdant-app/src/ui/`** implementing the typed seams in §4 (`action`, `continuous`, `text_field`, `overlay`, `scroll`, `drag`, `gesture_surface`) using pure Wave 2 GPUI code.
2. **Migrate callers module-by-module** (`menu.rs`, `dialogs.rs`, `devices/`, `mixer.rs`, `roll.rs`, `arrange.rs`, `ui_controls.rs`) from `proto_*.rs` to `ui::*`, validating `UiAuthority` at every domain boundary.
3. **Retire Proto-UI 0.3 runtime & pin**: Once no caller references `proto_*.rs`, remove `frontend/proto-ui/generated/*` and `frontend/proto-ui/tools/` 0.3 bridge scripts cleanly in Wave 2.
4. **Track Proto-UI 0.4 GPUI parity**: When `Proto-UI/Proto-UI` resolves `host-lowering` in `packages/compiler/targets/gpui/` for `traits`, `native_control` (`text-control`), and `presentation` (`overlay`/`focusScope`/`scroll`), swap in generated `Entity`s behind `verdant-app/src/ui/*.rs` with `proto-ui-gpui-support` (`features = ["gpui-blanket-into-element"]`) without altering application views.
