#[allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unused_variables,
    unused_mut,
    unused_imports,
    unused_parens,
    dead_code,
    unreachable_code,
    unreachable_patterns
)]
mod __pui_generated {
    use ::gpui as g;
    use ::proto_ui_gpui_support::{self as p, ActionOutcome};

    type Cx<'a, T> = g::Context<'a, T>;
    type Str = g::SharedString;
    type Sty = g::StyleRefinement;

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantPerformanceKeyData0 {
        pub generation: f64,
        pub pressed: bool,
    }

    fn __pui_changed_0(l: &VerdantPerformanceKeyData0, r: &VerdantPerformanceKeyData0) -> bool {
        p::diff_f64(l.generation, r.generation) || l.pressed != r.pressed
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantPerformanceKeyData1 {
        pub note: f64,
    }

    fn __pui_changed_1(l: &VerdantPerformanceKeyData1, r: &VerdantPerformanceKeyData1) -> bool {
        p::diff_f64(l.note, r.note)
    }

    #[derive(Clone, Debug)]
    pub struct VerdantPerformanceKeyProps {
        pub scope: String,
        pub note: f64,
        pub label: String,
        pub disabled: bool,
        pub momentary: bool,
        pub authority: String,
    }

    impl VerdantPerformanceKeyProps {
        pub fn new() -> Self {
            Self {
                scope: String::from(""),
                note: 60.0,
                label: String::from(""),
                disabled: false,
                momentary: false,
                authority: String::from(""),
            }
        }
    }

    impl Default for VerdantPerformanceKeyProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantPerformanceKeyProjection {
        scope: String,
        note: f64,
        label: String,
        disabled: bool,
        momentary: bool,
        authority: String,
        direct: bool,
        touchActive: bool,
        typing: bool,
        latched: bool,
        pressed: bool,
        effectivePressed: bool,
        deliveryGen: f64,
    }

    impl VerdantPerformanceKeyProjection {
        pub fn scope(&self) -> &str {
            self.scope.as_str()
        }

        pub fn note(&self) -> f64 {
            self.note
        }

        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn disabled(&self) -> bool {
            self.disabled
        }

        pub fn momentary(&self) -> bool {
            self.momentary
        }

        pub fn authority(&self) -> &str {
            self.authority.as_str()
        }

        pub fn direct(&self) -> bool {
            self.direct
        }

        pub fn touchActive(&self) -> bool {
            self.touchActive
        }

        pub fn typing(&self) -> bool {
            self.typing
        }

        pub fn latched(&self) -> bool {
            self.latched
        }

        pub fn pressed(&self) -> bool {
            self.pressed
        }

        pub fn effectivePressed(&self) -> bool {
            self.effectivePressed
        }

        pub fn deliveryGen(&self) -> f64 {
            self.deliveryGen
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantPerformanceKeySignal {
        pressedChanged(VerdantPerformanceKeyData0),
        momentaryTriggered(VerdantPerformanceKeyData1),
    }

    impl g::EventEmitter<VerdantPerformanceKeySignal> for VerdantPerformanceKey {}

    pub struct VerdantPerformanceKey {
        props: VerdantPerformanceKeyProps,
        style_projection: Option<Box<dyn Fn(&VerdantPerformanceKeyProjection, &mut Sty)>>,
        field_0: bool,
        field_1: bool,
        field_2: bool,
        field_3: bool,
        field_4: bool,
        field_5: f64,
        publication: p::PublicationQueue<VerdantPerformanceKeyCommand>,
    }

    pub struct VerdantPerformanceKeyActions<'a, 'app> {
        owner: &'a mut VerdantPerformanceKey,
        cx: &'a mut Cx<'app, VerdantPerformanceKey>,
    }

    impl VerdantPerformanceKeyActions<'_, '_> {
        pub fn syncPressed(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantPerformanceKeyCommand::Action19, __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn setDirect(&mut self, arg_0: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantPerformanceKeyCommand::Action20(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn setTouch(&mut self, arg_0: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantPerformanceKeyCommand::Action21(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn setTyping(&mut self, arg_0: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantPerformanceKeyCommand::Action22(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn activateToggle(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantPerformanceKeyCommand::Action23, __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn cancel(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantPerformanceKeyCommand::Action24, __pui_c)
                },
                |_, _| {},
            )
        }
    }

    enum VerdantPerformanceKeyCommand {
        Props(VerdantPerformanceKeyProps),
        Action19,
        Action20(bool),
        Action21(bool),
        Action22(bool),
        Action23,
        Action24,
    }

    impl VerdantPerformanceKey {
        pub fn new(props: VerdantPerformanceKeyProps) -> Self {
            let field_0 = false;
            let field_1 = false;
            let field_2 = false;
            let field_3 = false;
            let field_4 = false;
            let field_5 = 0.0;
            Self {
                props,
                style_projection: None,
                field_0,
                field_1,
                field_2,
                field_3,
                field_4,
                field_5,
                publication: p::PublicationQueue::new(),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&VerdantPerformanceKeyProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantPerformanceKeyProjection {
            VerdantPerformanceKeyProjection {
                scope: String::from(self.props.scope.as_str()),
                note: self.props.note,
                label: String::from(self.props.label.as_str()),
                disabled: self.props.disabled,
                momentary: self.props.momentary,
                authority: String::from(self.props.authority.as_str()),
                direct: self.field_0,
                touchActive: self.field_1,
                typing: self.field_2,
                latched: self.field_3,
                pressed: self.field_4,
                effectivePressed: Self::__pui_fn_6(
                    self.props.disabled,
                    self.field_0,
                    self.field_1,
                    self.field_2,
                    self.field_3,
                ),
                deliveryGen: self.field_5,
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantPerformanceKeyProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantPerformanceKeyCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantPerformanceKeyActions<'a, 'app> {
            VerdantPerformanceKeyActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantPerformanceKeyCommand,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            if self.publication.publishing {
                self.publication.q.push_back(cmd);
                return ActionOutcome::Queued;
            }
            self.__pui_run(cmd, cx)
        }

        fn __pui_resume(&mut self, cx: &mut Cx<Self>) {
            self.publication.publishing = false;
            while !self.publication.publishing {
                let Some(cmd) = self.publication.q.pop_front() else {
                    break;
                };
                self.__pui_run(cmd, cx);
            }
        }

        fn __pui_run(
            &mut self,
            cmd: VerdantPerformanceKeyCommand,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            match cmd {
                VerdantPerformanceKeyCommand::Props(props) => {
                    let changed = self.props.scope != props.scope
                        || p::diff_f64(self.props.note, props.note)
                        || self.props.label != props.label
                        || self.props.disabled != props.disabled
                        || self.props.momentary != props.momentary
                        || self.props.authority != props.authority;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantPerformanceKeyCommand::Action19 => self.__pui_action_19(cx),
                VerdantPerformanceKeyCommand::Action20(arg_0) => self.__pui_action_20(cx, arg_0),
                VerdantPerformanceKeyCommand::Action21(arg_0) => self.__pui_action_21(cx, arg_0),
                VerdantPerformanceKeyCommand::Action22(arg_0) => self.__pui_action_22(cx, arg_0),
                VerdantPerformanceKeyCommand::Action23 => self.__pui_action_23(cx),
                VerdantPerformanceKeyCommand::Action24 => self.__pui_action_24(cx),
            }
        }

        fn __pui_action_19(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut pending_4 = p::PendingWrite::new(&self.field_4);
            let mut pending_5 = p::PendingWrite::new(&self.field_5);
            let mut effect_1: Option<(VerdantPerformanceKeyData0,)> = None;
            let local_2: bool = !self.props.disabled
                && (self.field_0 || self.field_1 || self.field_2 || self.field_3);
            if local_2 != *pending_4.read() {
                let local_3: f64 = *pending_5.read() + 1.0;
                pending_4.write(local_2);
                pending_5.write(local_3);
                effect_1 = Some((VerdantPerformanceKeyData0 {
                    pressed: local_2,
                    generation: local_3,
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_4.finish() {
                changed |= self.field_4 != next;
                self.field_4 = next;
            }
            if let Some(next) = pending_5.finish() {
                changed |= p::diff_f64(self.field_5, next);
                self.field_5 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_4) = effect_1.take() {
                cx.emit(VerdantPerformanceKeySignal::pressedChanged(prepared_4.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_20(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_4 = p::PendingWrite::new(&self.field_4);
            let mut pending_5 = p::PendingWrite::new(&self.field_5);
            let mut effect_1: Option<(VerdantPerformanceKeyData0,)> = None;
            let mut effect_2: Option<(VerdantPerformanceKeyData1,)> = None;
            if arg_0 && self.props.disabled {
                return ActionOutcome::Committed;
            }
            pending_0.write(arg_0);
            let local_3: bool =
                !self.props.disabled && (arg_0 || self.field_1 || self.field_2 || self.field_3);
            if local_3 != *pending_4.read() {
                let local_4: f64 = *pending_5.read() + 1.0;
                pending_4.write(local_3);
                pending_5.write(local_4);
                effect_1 = Some((VerdantPerformanceKeyData0 {
                    pressed: local_3,
                    generation: local_4,
                },));
            }
            if arg_0 && self.props.momentary {
                effect_2 = Some((VerdantPerformanceKeyData1 {
                    note: self.props.note,
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
            }
            if let Some(next) = pending_4.finish() {
                changed |= self.field_4 != next;
                self.field_4 = next;
            }
            if let Some(next) = pending_5.finish() {
                changed |= p::diff_f64(self.field_5, next);
                self.field_5 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_5) = effect_1.take() {
                cx.emit(VerdantPerformanceKeySignal::pressedChanged(prepared_5.0));
            }
            if let Some(prepared_6) = effect_2.take() {
                cx.emit(VerdantPerformanceKeySignal::momentaryTriggered(
                    prepared_6.0,
                ));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_21(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_4 = p::PendingWrite::new(&self.field_4);
            let mut pending_5 = p::PendingWrite::new(&self.field_5);
            let mut effect_1: Option<(VerdantPerformanceKeyData0,)> = None;
            if arg_0 && self.props.disabled {
                return ActionOutcome::Committed;
            }
            pending_1.write(arg_0);
            let local_2: bool =
                !self.props.disabled && (self.field_0 || arg_0 || self.field_2 || self.field_3);
            if local_2 != *pending_4.read() {
                let local_3: f64 = *pending_5.read() + 1.0;
                pending_4.write(local_2);
                pending_5.write(local_3);
                effect_1 = Some((VerdantPerformanceKeyData0 {
                    pressed: local_2,
                    generation: local_3,
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_1.finish() {
                changed |= self.field_1 != next;
                self.field_1 = next;
            }
            if let Some(next) = pending_4.finish() {
                changed |= self.field_4 != next;
                self.field_4 = next;
            }
            if let Some(next) = pending_5.finish() {
                changed |= p::diff_f64(self.field_5, next);
                self.field_5 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_4) = effect_1.take() {
                cx.emit(VerdantPerformanceKeySignal::pressedChanged(prepared_4.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_22(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_4 = p::PendingWrite::new(&self.field_4);
            let mut pending_5 = p::PendingWrite::new(&self.field_5);
            let mut effect_1: Option<(VerdantPerformanceKeyData0,)> = None;
            let mut effect_2: Option<(VerdantPerformanceKeyData1,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            let local_3: bool = *pending_2.read();
            pending_2.write(arg_0);
            let local_4: bool =
                !self.props.disabled && (self.field_0 || self.field_1 || arg_0 || self.field_3);
            if local_4 != *pending_4.read() {
                let local_5: f64 = *pending_5.read() + 1.0;
                pending_4.write(local_4);
                pending_5.write(local_5);
                effect_1 = Some((VerdantPerformanceKeyData0 {
                    pressed: local_4,
                    generation: local_5,
                },));
            }
            if arg_0 && self.props.momentary && !local_3 {
                effect_2 = Some((VerdantPerformanceKeyData1 {
                    note: self.props.note,
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_2.finish() {
                changed |= self.field_2 != next;
                self.field_2 = next;
            }
            if let Some(next) = pending_4.finish() {
                changed |= self.field_4 != next;
                self.field_4 = next;
            }
            if let Some(next) = pending_5.finish() {
                changed |= p::diff_f64(self.field_5, next);
                self.field_5 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_6) = effect_1.take() {
                cx.emit(VerdantPerformanceKeySignal::pressedChanged(prepared_6.0));
            }
            if let Some(prepared_7) = effect_2.take() {
                cx.emit(VerdantPerformanceKeySignal::momentaryTriggered(
                    prepared_7.0,
                ));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_23(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut pending_4 = p::PendingWrite::new(&self.field_4);
            let mut pending_5 = p::PendingWrite::new(&self.field_5);
            let mut effect_1: Option<(VerdantPerformanceKeyData1,)> = None;
            let mut effect_2: Option<(VerdantPerformanceKeyData0,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            if self.props.momentary {
                effect_1 = Some((VerdantPerformanceKeyData1 {
                    note: self.props.note,
                },));
                p::begin_delivery(cx);
                if let Some(prepared_3) = effect_1.take() {
                    cx.emit(VerdantPerformanceKeySignal::momentaryTriggered(
                        prepared_3.0,
                    ));
                }
                self.publication.mark(cx, true, Self::__pui_resume);
                return ActionOutcome::Committed;
            }
            let local_4: bool = !*pending_3.read();
            pending_3.write(local_4);
            let local_5: bool =
                !self.props.disabled && (self.field_0 || self.field_1 || self.field_2 || local_4);
            if local_5 != *pending_4.read() {
                let local_6: f64 = *pending_5.read() + 1.0;
                pending_4.write(local_5);
                pending_5.write(local_6);
                effect_2 = Some((VerdantPerformanceKeyData0 {
                    pressed: local_5,
                    generation: local_6,
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            if let Some(next) = pending_4.finish() {
                changed |= self.field_4 != next;
                self.field_4 = next;
            }
            if let Some(next) = pending_5.finish() {
                changed |= p::diff_f64(self.field_5, next);
                self.field_5 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_7) = effect_2.take() {
                cx.emit(VerdantPerformanceKeySignal::pressedChanged(prepared_7.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_24(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut pending_4 = p::PendingWrite::new(&self.field_4);
            let mut pending_5 = p::PendingWrite::new(&self.field_5);
            let mut effect_1: Option<(VerdantPerformanceKeyData0,)> = None;
            pending_0.write(false);
            pending_1.write(false);
            pending_2.write(false);
            pending_3.write(false);
            if *pending_4.read() {
                let local_2: f64 = *pending_5.read() + 1.0;
                pending_4.write(false);
                pending_5.write(local_2);
                effect_1 = Some((VerdantPerformanceKeyData0 {
                    pressed: false,
                    generation: local_2,
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
            }
            if let Some(next) = pending_1.finish() {
                changed |= self.field_1 != next;
                self.field_1 = next;
            }
            if let Some(next) = pending_2.finish() {
                changed |= self.field_2 != next;
                self.field_2 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            if let Some(next) = pending_4.finish() {
                changed |= self.field_4 != next;
                self.field_4 = next;
            }
            if let Some(next) = pending_5.finish() {
                changed |= p::diff_f64(self.field_5, next);
                self.field_5 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_3) = effect_1.take() {
                cx.emit(VerdantPerformanceKeySignal::pressedChanged(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_fn_6(p3: bool, f0: bool, f1: bool, f2: bool, f3: bool) -> bool {
            !p3 && (f0 || f1 || f2 || f3)
        }
    }

    impl g::Render for VerdantPerformanceKey {
        fn render(&mut self, _window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let text_1 = Str::from(self.props.label.as_str());
            let mut node = g::div()
                .id(("VerdantPerformanceKey", cx.entity_id()))
                .role(g::Role::Button);
            node = node.aria_label(text_1.clone());
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.tab_index(0);
            node = node.on_click(cx.listener(|view, _: &g::ClickEvent, _, cx| {
                p::dispatch_action(
                    !view.publication.publishing,
                    view,
                    cx,
                    move |__pui_v, __pui_c| {
                        __pui_v.__pui_submit(VerdantPerformanceKeyCommand::Action23, __pui_c)
                    },
                    |_, _| {},
                );
            }));
            node = node.child(text_1);
            node
        }
    }
}

pub use self::__pui_generated::*;
