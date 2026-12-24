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
    pub struct VerdantNormalizedKnobData0 {
        pub normalized: f64,
    }

    fn __pui_changed_0(l: &VerdantNormalizedKnobData0, r: &VerdantNormalizedKnobData0) -> bool {
        p::diff_f64(l.normalized, r.normalized)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantNormalizedKnobData1 {
        pub normalized: f64,
        pub origin: f64,
        pub reset: bool,
    }

    fn __pui_changed_1(l: &VerdantNormalizedKnobData1, r: &VerdantNormalizedKnobData1) -> bool {
        p::diff_f64(l.normalized, r.normalized)
            || p::diff_f64(l.origin, r.origin)
            || l.reset != r.reset
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantNormalizedKnobData2 {
        pub reason: String,
        pub restore: f64,
    }

    fn __pui_changed_2(l: &VerdantNormalizedKnobData2, r: &VerdantNormalizedKnobData2) -> bool {
        l.reason != r.reason || p::diff_f64(l.restore, r.restore)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantNormalizedKnobData3 {
        pub label: String,
    }

    fn __pui_changed_3(l: &VerdantNormalizedKnobData3, r: &VerdantNormalizedKnobData3) -> bool {
        l.label != r.label
    }

    #[derive(Clone, Debug)]
    pub struct VerdantNormalizedKnobProps {
        pub label: String,
        pub acceptedNorm: f64,
        pub defaultNorm: f64,
        pub stepNorm: f64,
        pub disabled: bool,
        pub basisKey: String,
    }

    impl VerdantNormalizedKnobProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
                acceptedNorm: 0.0,
                defaultNorm: 0.0,
                stepNorm: 0.01,
                disabled: false,
                basisKey: String::from(""),
            }
        }
    }

    impl Default for VerdantNormalizedKnobProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantNormalizedKnobProjection {
        label: String,
        acceptedNorm: f64,
        defaultNorm: f64,
        stepNorm: f64,
        disabled: bool,
        basisKey: String,
        phase: String,
        liveNorm: f64,
        initialNorm: f64,
        inputKind: String,
        focused: bool,
        active: bool,
        dragging: bool,
        displayNorm: f64,
    }

    impl VerdantNormalizedKnobProjection {
        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn acceptedNorm(&self) -> f64 {
            self.acceptedNorm
        }

        pub fn defaultNorm(&self) -> f64 {
            self.defaultNorm
        }

        pub fn stepNorm(&self) -> f64 {
            self.stepNorm
        }

        pub fn disabled(&self) -> bool {
            self.disabled
        }

        pub fn basisKey(&self) -> &str {
            self.basisKey.as_str()
        }

        pub fn phase(&self) -> &str {
            self.phase.as_str()
        }

        pub fn liveNorm(&self) -> f64 {
            self.liveNorm
        }

        pub fn initialNorm(&self) -> f64 {
            self.initialNorm
        }

        pub fn inputKind(&self) -> &str {
            self.inputKind.as_str()
        }

        pub fn focused(&self) -> bool {
            self.focused
        }

        pub fn active(&self) -> bool {
            self.active
        }

        pub fn dragging(&self) -> bool {
            self.dragging
        }

        pub fn displayNorm(&self) -> f64 {
            self.displayNorm
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantNormalizedKnobSignal {
        valuePreview(VerdantNormalizedKnobData0),
        valueCommit(VerdantNormalizedKnobData1),
        interactionCancel(VerdantNormalizedKnobData2),
        exactEntryRequested(VerdantNormalizedKnobData3),
    }

    impl g::EventEmitter<VerdantNormalizedKnobSignal> for VerdantNormalizedKnob {}

    pub struct VerdantNormalizedKnob {
        props: VerdantNormalizedKnobProps,
        style_projection: Option<Box<dyn Fn(&VerdantNormalizedKnobProjection, &mut Sty)>>,
        field_0: String,
        field_1: f64,
        field_2: f64,
        field_3: String,
        field_4: bool,
        publication: p::PublicationQueue<VerdantNormalizedKnobCommand>,
    }

    pub struct VerdantNormalizedKnobActions<'a, 'app> {
        owner: &'a mut VerdantNormalizedKnob,
        cx: &'a mut Cx<'app, VerdantNormalizedKnob>,
    }

    impl VerdantNormalizedKnobActions<'_, '_> {
        pub fn begin(&mut self, arg_0: String, arg_1: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantNormalizedKnobCommand::Action19(arg_0, arg_1),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn preview(&mut self, arg_0: f64, arg_1: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantNormalizedKnobCommand::Action20(arg_0, arg_1),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn finish(&mut self, arg_0: f64, arg_1: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantNormalizedKnobCommand::Action21(arg_0, arg_1),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn commitDirect(&mut self, arg_0: f64, arg_1: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantNormalizedKnobCommand::Action22(arg_0, arg_1),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn cancel(&mut self, arg_0: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantNormalizedKnobCommand::Action23(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn syncIdle(&mut self, arg_0: f64) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantNormalizedKnobCommand::Action24(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn requestExactEntry(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantNormalizedKnobCommand::Action25, __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn setFocused(&mut self, arg_0: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantNormalizedKnobCommand::Action26(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }
    }

    enum VerdantNormalizedKnobCommand {
        Props(VerdantNormalizedKnobProps),
        Action19(String, bool),
        Action20(f64, bool),
        Action21(f64, bool),
        Action22(f64, bool),
        Action23(String),
        Action24(f64),
        Action25,
        Action26(bool),
    }

    impl VerdantNormalizedKnob {
        pub fn new(props: VerdantNormalizedKnobProps) -> Self {
            let field_0 = String::from("idle");
            let field_1 = props.acceptedNorm;
            let field_2 = props.acceptedNorm;
            let field_3 = String::from("");
            let field_4 = false;
            Self {
                props,
                style_projection: None,
                field_0,
                field_1,
                field_2,
                field_3,
                field_4,
                publication: p::PublicationQueue::new(),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&VerdantNormalizedKnobProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantNormalizedKnobProjection {
            VerdantNormalizedKnobProjection {
                label: String::from(self.props.label.as_str()),
                acceptedNorm: self.props.acceptedNorm,
                defaultNorm: self.props.defaultNorm,
                stepNorm: self.props.stepNorm,
                disabled: self.props.disabled,
                basisKey: String::from(self.props.basisKey.as_str()),
                phase: String::from(self.field_0.as_str()),
                liveNorm: self.field_1,
                initialNorm: self.field_2,
                inputKind: String::from(self.field_3.as_str()),
                focused: self.field_4,
                active: Self::__pui_fn_5(self.field_0.as_str()),
                dragging: Self::__pui_fn_6(self.field_0.as_str()),
                displayNorm: Self::__pui_fn_7(
                    self.field_0.as_str(),
                    self.props.acceptedNorm,
                    self.field_1,
                ),
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantNormalizedKnobProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantNormalizedKnobCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantNormalizedKnobActions<'a, 'app> {
            VerdantNormalizedKnobActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantNormalizedKnobCommand,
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
            cmd: VerdantNormalizedKnobCommand,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            match cmd {
                VerdantNormalizedKnobCommand::Props(props) => {
                    let changed = self.props.label != props.label
                        || p::diff_f64(self.props.acceptedNorm, props.acceptedNorm)
                        || p::diff_f64(self.props.defaultNorm, props.defaultNorm)
                        || p::diff_f64(self.props.stepNorm, props.stepNorm)
                        || self.props.disabled != props.disabled
                        || self.props.basisKey != props.basisKey;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantNormalizedKnobCommand::Action19(arg_0, arg_1) => {
                    self.__pui_action_19(cx, arg_0, arg_1)
                }
                VerdantNormalizedKnobCommand::Action20(arg_0, arg_1) => {
                    self.__pui_action_20(cx, arg_0, arg_1)
                }
                VerdantNormalizedKnobCommand::Action21(arg_0, arg_1) => {
                    self.__pui_action_21(cx, arg_0, arg_1)
                }
                VerdantNormalizedKnobCommand::Action22(arg_0, arg_1) => {
                    self.__pui_action_22(cx, arg_0, arg_1)
                }
                VerdantNormalizedKnobCommand::Action23(arg_0) => self.__pui_action_23(cx, arg_0),
                VerdantNormalizedKnobCommand::Action24(arg_0) => self.__pui_action_24(cx, arg_0),
                VerdantNormalizedKnobCommand::Action25 => self.__pui_action_25(cx),
                VerdantNormalizedKnobCommand::Action26(arg_0) => self.__pui_action_26(cx, arg_0),
            }
        }

        fn __pui_action_19(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: String,
            arg_1: bool,
        ) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut effect_1: Option<(VerdantNormalizedKnobData1,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            let local_2: f64 = self.props.acceptedNorm;
            if arg_1 {
                let local_3: f64 = self.props.defaultNorm;
                pending_0.write(String::from("idle"));
                pending_3.write(String::from(""));
                pending_1.write(local_2);
                effect_1 = Some((VerdantNormalizedKnobData1 {
                    normalized: local_3,
                    origin: local_2,
                    reset: true,
                },));
                let mut changed = false;
                if let Some(next) = pending_0.finish() {
                    changed |= self.field_0 != next;
                    self.field_0 = next;
                }
                if let Some(next) = pending_3.finish() {
                    changed |= self.field_3 != next;
                    self.field_3 = next;
                }
                if let Some(next) = pending_1.finish() {
                    changed |= p::diff_f64(self.field_1, next);
                    self.field_1 = next;
                }
                p::begin_delivery(cx);
                if changed {
                    cx.notify();
                }
                if let Some(prepared_4) = effect_1.take() {
                    cx.emit(VerdantNormalizedKnobSignal::valueCommit(prepared_4.0));
                }
                self.publication.mark(cx, true, Self::__pui_resume);
                return ActionOutcome::Committed;
            }
            pending_0.write(String::from("armed"));
            pending_3.write(arg_0);
            pending_2.write(local_2);
            pending_1.write(local_2);
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            if let Some(next) = pending_2.finish() {
                changed |= p::diff_f64(self.field_2, next);
                self.field_2 = next;
            }
            if let Some(next) = pending_1.finish() {
                changed |= p::diff_f64(self.field_1, next);
                self.field_1 = next;
            }
            if changed {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_20(&mut self, cx: &mut Cx<Self>, arg_0: f64, arg_1: bool) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut effect_1: Option<(VerdantNormalizedKnobData0,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            let local_2: String = String::from(pending_0.read().as_str());
            if local_2.as_str() == "idle" {
                return ActionOutcome::Committed;
            }
            if local_2.as_str() == "armed" && !arg_1 {
                return ActionOutcome::Committed;
            }
            pending_0.write(String::from("dragging"));
            pending_1.write(arg_0);
            effect_1 = Some((VerdantNormalizedKnobData0 { normalized: arg_0 },));
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
            }
            if let Some(next) = pending_1.finish() {
                changed |= p::diff_f64(self.field_1, next);
                self.field_1 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_3) = effect_1.take() {
                cx.emit(VerdantNormalizedKnobSignal::valuePreview(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_21(&mut self, cx: &mut Cx<Self>, arg_0: f64, arg_1: bool) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut effect_1: Option<(VerdantNormalizedKnobData1,)> = None;
            let mut effect_2: Option<(VerdantNormalizedKnobData2,)> = None;
            let local_3: String = String::from(pending_0.read().as_str());
            let local_4: f64 = self.props.acceptedNorm;
            let local_5: f64 = self.field_2;
            pending_0.write(String::from("idle"));
            pending_3.write(String::from(""));
            pending_1.write(local_4);
            if local_3.as_str() == "idle" {
                let mut changed = false;
                if let Some(next) = pending_0.finish() {
                    changed |= self.field_0 != next;
                    self.field_0 = next;
                }
                if let Some(next) = pending_3.finish() {
                    changed |= self.field_3 != next;
                    self.field_3 = next;
                }
                if let Some(next) = pending_1.finish() {
                    changed |= p::diff_f64(self.field_1, next);
                    self.field_1 = next;
                }
                if changed {
                    p::begin_delivery(cx);
                    cx.notify();
                    self.publication.mark(cx, true, Self::__pui_resume);
                }
                return ActionOutcome::Committed;
            }
            if arg_1 && local_3.as_str() == "dragging" {
                effect_1 = Some((VerdantNormalizedKnobData1 {
                    normalized: arg_0,
                    origin: local_5,
                    reset: false,
                },));
            } else {
                effect_2 = Some((VerdantNormalizedKnobData2 {
                    restore: local_4,
                    reason: String::from("release-without-drag"),
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            if let Some(next) = pending_1.finish() {
                changed |= p::diff_f64(self.field_1, next);
                self.field_1 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_6) = effect_1.take() {
                cx.emit(VerdantNormalizedKnobSignal::valueCommit(prepared_6.0));
            }
            if let Some(prepared_7) = effect_2.take() {
                cx.emit(VerdantNormalizedKnobSignal::interactionCancel(prepared_7.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_22(&mut self, cx: &mut Cx<Self>, arg_0: f64, arg_1: bool) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut effect_1: Option<(VerdantNormalizedKnobData1,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            let local_2: f64 = self.props.acceptedNorm;
            pending_0.write(String::from("idle"));
            pending_3.write(String::from(""));
            pending_1.write(local_2);
            effect_1 = Some((VerdantNormalizedKnobData1 {
                normalized: arg_0,
                origin: local_2,
                reset: arg_1,
            },));
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            if let Some(next) = pending_1.finish() {
                changed |= p::diff_f64(self.field_1, next);
                self.field_1 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_3) = effect_1.take() {
                cx.emit(VerdantNormalizedKnobSignal::valueCommit(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_23(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut effect_1: Option<(VerdantNormalizedKnobData2,)> = None;
            let local_2: bool = pending_0.read().as_str() != "idle";
            let local_3: f64 = self.props.acceptedNorm;
            pending_0.write(String::from("idle"));
            pending_3.write(String::from(""));
            pending_1.write(local_3);
            if local_2 {
                effect_1 = Some((VerdantNormalizedKnobData2 {
                    restore: local_3,
                    reason: arg_0,
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            if let Some(next) = pending_1.finish() {
                changed |= p::diff_f64(self.field_1, next);
                self.field_1 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_4) = effect_1.take() {
                cx.emit(VerdantNormalizedKnobSignal::interactionCancel(prepared_4.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_24(&mut self, cx: &mut Cx<Self>, arg_0: f64) -> ActionOutcome {
            let __prev_1 = self.field_1;
            let __prev_2 = self.field_2;
            if self.field_0.as_str() == "idle" {
                self.field_1 = arg_0;
                self.field_2 = arg_0;
            }
            if p::diff_f64(__prev_1, self.field_1) || p::diff_f64(__prev_2, self.field_2) {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_25(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut effect_1: Option<(VerdantNormalizedKnobData3,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantNormalizedKnobData3 {
                label: String::from(self.props.label.as_str()),
            },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantNormalizedKnobSignal::exactEntryRequested(
                    prepared_2.0,
                ));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_26(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let __prev_4 = self.field_4;
            self.field_4 = arg_0;
            if __prev_4 != self.field_4 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_fn_5(f0: &str) -> bool {
            f0 != "idle"
        }

        fn __pui_fn_6(f0: &str) -> bool {
            f0 == "dragging"
        }

        fn __pui_fn_7(f0: &str, p1: f64, f1: f64) -> f64 {
            if f0 == "idle" {
                p1
            } else {
                f1
            }
        }
    }

    impl g::Render for VerdantNormalizedKnob {
        fn render(&mut self, _window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let text_1 = Str::from(self.props.label.as_str());
            let mut node = g::div();
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.child(g::Text::new(
                ("VerdantNormalizedKnob/1", cx.entity_id()).into(),
                text_1,
            ));
            node
        }
    }
}

pub use self::__pui_generated::*;
