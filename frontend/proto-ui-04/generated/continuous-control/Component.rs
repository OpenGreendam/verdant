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
    pub struct VerdantContinuousControlData0 {
        pub value: f64,
    }

    fn __pui_changed_0(
        l: &VerdantContinuousControlData0,
        r: &VerdantContinuousControlData0,
    ) -> bool {
        p::diff_f64(l.value, r.value)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantContinuousControlData1 {
        pub initial: f64,
        pub value: f64,
    }

    fn __pui_changed_1(
        l: &VerdantContinuousControlData1,
        r: &VerdantContinuousControlData1,
    ) -> bool {
        p::diff_f64(l.initial, r.initial) || p::diff_f64(l.value, r.value)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantContinuousControlData2 {
        pub reason: String,
        pub value: f64,
    }

    fn __pui_changed_2(
        l: &VerdantContinuousControlData2,
        r: &VerdantContinuousControlData2,
    ) -> bool {
        l.reason != r.reason || p::diff_f64(l.value, r.value)
    }

    #[derive(Clone, Debug)]
    pub struct VerdantContinuousControlProps {
        pub label: String,
        pub value: f64,
        pub min: f64,
        pub max: f64,
        pub defaultValue: f64,
        pub step: f64,
        pub fineStep: f64,
        pub dragMode: String,
        pub trackPress: String,
        pub doubleAction: String,
        pub tapAction: String,
        pub keyMode: String,
        pub previewEcho: bool,
        pub disabled: bool,
        pub authority: String,
    }

    impl VerdantContinuousControlProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
                value: 0.0,
                min: 0.0,
                max: 1.0,
                defaultValue: 0.0,
                step: 0.01,
                fineStep: 0.001,
                dragMode: String::from("absolute"),
                trackPress: String::from("jump"),
                doubleAction: String::from("reset"),
                tapAction: String::from("none"),
                keyMode: String::from("scalar"),
                previewEcho: false,
                disabled: false,
                authority: String::from(""),
            }
        }
    }

    impl Default for VerdantContinuousControlProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantContinuousControlProjection {
        label: String,
        value: f64,
        min: f64,
        max: f64,
        defaultValue: f64,
        step: f64,
        fineStep: f64,
        disabled: bool,
        authority: String,
        phase: String,
        liveValue: f64,
        initialValue: f64,
        dragOrigin: f64,
        focused: bool,
        active: bool,
        dragging: bool,
    }

    impl VerdantContinuousControlProjection {
        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn value(&self) -> f64 {
            self.value
        }

        pub fn min(&self) -> f64 {
            self.min
        }

        pub fn max(&self) -> f64 {
            self.max
        }

        pub fn defaultValue(&self) -> f64 {
            self.defaultValue
        }

        pub fn step(&self) -> f64 {
            self.step
        }

        pub fn fineStep(&self) -> f64 {
            self.fineStep
        }

        pub fn disabled(&self) -> bool {
            self.disabled
        }

        pub fn authority(&self) -> &str {
            self.authority.as_str()
        }

        pub fn phase(&self) -> &str {
            self.phase.as_str()
        }

        pub fn liveValue(&self) -> f64 {
            self.liveValue
        }

        pub fn initialValue(&self) -> f64 {
            self.initialValue
        }

        pub fn dragOrigin(&self) -> f64 {
            self.dragOrigin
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
    }

    #[derive(Clone, Debug)]
    pub enum VerdantContinuousControlSignal {
        started(VerdantContinuousControlData0),
        previewed(VerdantContinuousControlData0),
        committed(VerdantContinuousControlData1),
        canceled(VerdantContinuousControlData2),
        activated(VerdantContinuousControlData0),
        editRequested(VerdantContinuousControlData0),
    }

    impl g::EventEmitter<VerdantContinuousControlSignal> for VerdantContinuousControl {}

    pub struct VerdantContinuousControl {
        props: VerdantContinuousControlProps,
        style_projection: Option<Box<dyn Fn(&VerdantContinuousControlProjection, &mut Sty)>>,
        field_0: String,
        field_1: f64,
        field_2: f64,
        field_3: f64,
        field_4: bool,
        publication: p::PublicationQueue<VerdantContinuousControlCommand>,
    }

    pub struct VerdantContinuousControlActions<'a, 'app> {
        owner: &'a mut VerdantContinuousControl,
        cx: &'a mut Cx<'app, VerdantContinuousControl>,
    }

    impl VerdantContinuousControlActions<'_, '_> {
        pub fn begin(&mut self, arg_0: f64, arg_1: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantContinuousControlCommand::Action21(arg_0, arg_1),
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
                        VerdantContinuousControlCommand::Action22(arg_0, arg_1),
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
                        VerdantContinuousControlCommand::Action23(arg_0, arg_1),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn commitDirect(&mut self, arg_0: f64) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantContinuousControlCommand::Action24(arg_0), __pui_c)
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
                    __pui_v.__pui_submit(VerdantContinuousControlCommand::Action25(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn syncExternalValue(&mut self, arg_0: f64, arg_1: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantContinuousControlCommand::Action26(arg_0, arg_1),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn requestActivate(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantContinuousControlCommand::Action27, __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn requestEdit(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantContinuousControlCommand::Action28, __pui_c)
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
                    __pui_v.__pui_submit(VerdantContinuousControlCommand::Action29(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }
    }

    enum VerdantContinuousControlCommand {
        Props(VerdantContinuousControlProps),
        Action21(f64, bool),
        Action22(f64, bool),
        Action23(f64, bool),
        Action24(f64),
        Action25(String),
        Action26(f64, bool),
        Action27,
        Action28,
        Action29(bool),
    }

    impl VerdantContinuousControl {
        pub fn new(props: VerdantContinuousControlProps) -> Self {
            let field_0 = String::from("idle");
            let field_1 = props.value;
            let field_2 = props.value;
            let field_3 = props.value;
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
            s: impl Fn(&VerdantContinuousControlProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantContinuousControlProjection {
            VerdantContinuousControlProjection {
                label: String::from(self.props.label.as_str()),
                value: self.props.value,
                min: self.props.min,
                max: self.props.max,
                defaultValue: self.props.defaultValue,
                step: self.props.step,
                fineStep: self.props.fineStep,
                disabled: self.props.disabled,
                authority: String::from(self.props.authority.as_str()),
                phase: String::from(self.field_0.as_str()),
                liveValue: self.field_1,
                initialValue: self.field_2,
                dragOrigin: self.field_3,
                focused: self.field_4,
                active: Self::__pui_fn_5(self.field_0.as_str()),
                dragging: Self::__pui_fn_6(self.field_0.as_str()),
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantContinuousControlProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantContinuousControlCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantContinuousControlActions<'a, 'app> {
            VerdantContinuousControlActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantContinuousControlCommand,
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
            cmd: VerdantContinuousControlCommand,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            match cmd {
                VerdantContinuousControlCommand::Props(props) => {
                    let changed = self.props.label != props.label
                        || p::diff_f64(self.props.value, props.value)
                        || p::diff_f64(self.props.min, props.min)
                        || p::diff_f64(self.props.max, props.max)
                        || p::diff_f64(self.props.defaultValue, props.defaultValue)
                        || p::diff_f64(self.props.step, props.step)
                        || p::diff_f64(self.props.fineStep, props.fineStep)
                        || self.props.disabled != props.disabled
                        || self.props.authority != props.authority;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantContinuousControlCommand::Action21(arg_0, arg_1) => {
                    self.__pui_action_21(cx, arg_0, arg_1)
                }
                VerdantContinuousControlCommand::Action22(arg_0, arg_1) => {
                    self.__pui_action_22(cx, arg_0, arg_1)
                }
                VerdantContinuousControlCommand::Action23(arg_0, arg_1) => {
                    self.__pui_action_23(cx, arg_0, arg_1)
                }
                VerdantContinuousControlCommand::Action24(arg_0) => self.__pui_action_24(cx, arg_0),
                VerdantContinuousControlCommand::Action25(arg_0) => self.__pui_action_25(cx, arg_0),
                VerdantContinuousControlCommand::Action26(arg_0, arg_1) => {
                    self.__pui_action_26(cx, arg_0, arg_1)
                }
                VerdantContinuousControlCommand::Action27 => self.__pui_action_27(cx),
                VerdantContinuousControlCommand::Action28 => self.__pui_action_28(cx),
                VerdantContinuousControlCommand::Action29(arg_0) => self.__pui_action_29(cx, arg_0),
            }
        }

        fn __pui_action_21(&mut self, cx: &mut Cx<Self>, arg_0: f64, arg_1: bool) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut effect_1: Option<(VerdantContinuousControlData0,)> = None;
            let mut effect_2: Option<(VerdantContinuousControlData0,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            let local_3: f64 = self.props.value;
            pending_0.write(if arg_1 {
                String::from("dragging")
            } else {
                String::from("armed")
            });
            pending_2.write(local_3);
            pending_3.write(arg_0);
            pending_1.write(arg_0);
            effect_1 = Some((VerdantContinuousControlData0 { value: local_3 },));
            if arg_1 {
                effect_2 = Some((VerdantContinuousControlData0 { value: arg_0 },));
            }
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
            }
            if let Some(next) = pending_2.finish() {
                changed |= p::diff_f64(self.field_2, next);
                self.field_2 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= p::diff_f64(self.field_3, next);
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
                cx.emit(VerdantContinuousControlSignal::started(prepared_4.0));
            }
            if let Some(prepared_5) = effect_2.take() {
                cx.emit(VerdantContinuousControlSignal::previewed(prepared_5.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_22(&mut self, cx: &mut Cx<Self>, arg_0: f64, arg_1: bool) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut effect_1: Option<(VerdantContinuousControlData0,)> = None;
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
            effect_1 = Some((VerdantContinuousControlData0 { value: arg_0 },));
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
                cx.emit(VerdantContinuousControlSignal::previewed(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_23(&mut self, cx: &mut Cx<Self>, arg_0: f64, arg_1: bool) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut effect_1: Option<(VerdantContinuousControlData1,)> = None;
            let mut effect_2: Option<(VerdantContinuousControlData0,)> = None;
            let mut effect_3: Option<(VerdantContinuousControlData2,)> = None;
            let local_4: String = String::from(pending_0.read().as_str());
            let local_5: f64 = self.field_2;
            let local_6: bool =
                local_4.as_str() == "dragging" || local_4.as_str() == "armed" && arg_1;
            pending_0.write(String::from("idle"));
            pending_1.write(arg_0);
            if local_6 {
                effect_1 = Some((VerdantContinuousControlData1 {
                    value: arg_0,
                    initial: local_5,
                },));
            } else {
                if self.props.tapAction.as_str() == "edit" {
                    effect_2 = Some((VerdantContinuousControlData0 { value: local_5 },));
                } else {
                    effect_3 = Some((VerdantContinuousControlData2 {
                        value: local_5,
                        reason: String::from("tap-cancel"),
                    },));
                }
            }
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
            if let Some(prepared_7) = effect_1.take() {
                cx.emit(VerdantContinuousControlSignal::committed(prepared_7.0));
            }
            if let Some(prepared_8) = effect_2.take() {
                cx.emit(VerdantContinuousControlSignal::editRequested(prepared_8.0));
            }
            if let Some(prepared_9) = effect_3.take() {
                cx.emit(VerdantContinuousControlSignal::canceled(prepared_9.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_24(&mut self, cx: &mut Cx<Self>, arg_0: f64) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut effect_1: Option<(VerdantContinuousControlData1,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            let local_2: f64 = self.props.value;
            pending_0.write(String::from("idle"));
            pending_1.write(arg_0);
            effect_1 = Some((VerdantContinuousControlData1 {
                value: arg_0,
                initial: local_2,
            },));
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
                cx.emit(VerdantContinuousControlSignal::committed(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_25(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut effect_1: Option<(VerdantContinuousControlData2,)> = None;
            let local_2: bool = pending_0.read().as_str() != "idle";
            let local_3: f64 = self.field_2;
            pending_0.write(String::from("idle"));
            pending_1.write(local_3);
            if local_2 {
                effect_1 = Some((VerdantContinuousControlData2 {
                    value: local_3,
                    reason: arg_0,
                },));
            }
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
            if let Some(prepared_4) = effect_1.take() {
                cx.emit(VerdantContinuousControlSignal::canceled(prepared_4.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_26(&mut self, cx: &mut Cx<Self>, arg_0: f64, arg_1: bool) -> ActionOutcome {
            let __prev_1 = self.field_1;
            if self.field_0.as_str() == "idle" || arg_1 {
                self.field_1 = arg_0;
            }
            if p::diff_f64(__prev_1, self.field_1) {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_27(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut effect_1: Option<(VerdantContinuousControlData0,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantContinuousControlData0 {
                value: self.props.value,
            },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantContinuousControlSignal::activated(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_28(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut effect_1: Option<(VerdantContinuousControlData0,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantContinuousControlData0 {
                value: self.props.value,
            },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantContinuousControlSignal::editRequested(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_29(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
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
    }

    impl g::Render for VerdantContinuousControl {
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
                ("VerdantContinuousControl/1", cx.entity_id()).into(),
                text_1,
            ));
            node
        }
    }
}

pub use self::__pui_generated::*;
