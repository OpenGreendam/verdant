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
    pub struct VerdantGestureSurfaceData0 {
        pub lease: f64,
        pub pointerKind: String,
        pub x: f64,
        pub y: f64,
    }

    fn __pui_changed_0(l: &VerdantGestureSurfaceData0, r: &VerdantGestureSurfaceData0) -> bool {
        p::diff_f64(l.lease, r.lease)
            || l.pointerKind != r.pointerKind
            || p::diff_f64(l.x, r.x)
            || p::diff_f64(l.y, r.y)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantGestureSurfaceData1 {
        pub lease: f64,
        pub pointerKind: String,
    }

    fn __pui_changed_1(l: &VerdantGestureSurfaceData1, r: &VerdantGestureSurfaceData1) -> bool {
        p::diff_f64(l.lease, r.lease) || l.pointerKind != r.pointerKind
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantGestureSurfaceData2 {
        pub lease: f64,
        pub reason: String,
    }

    fn __pui_changed_2(l: &VerdantGestureSurfaceData2, r: &VerdantGestureSurfaceData2) -> bool {
        p::diff_f64(l.lease, r.lease) || l.reason != r.reason
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantGestureSurfaceData3 {
        pub command: String,
    }

    fn __pui_changed_3(l: &VerdantGestureSurfaceData3, r: &VerdantGestureSurfaceData3) -> bool {
        l.command != r.command
    }

    #[derive(Clone, Debug)]
    pub struct VerdantGestureSurfaceProps {
        pub label: String,
        pub commandMode: String,
        pub disabled: bool,
        pub attached: bool,
        pub threshold: f64,
        pub authority: String,
    }

    impl VerdantGestureSurfaceProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
                commandMode: String::from(""),
                disabled: false,
                attached: false,
                threshold: 0.0,
                authority: String::from(""),
            }
        }
    }

    impl Default for VerdantGestureSurfaceProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantGestureSurfaceProjection {
        label: String,
        commandMode: String,
        disabled: bool,
        attached: bool,
        threshold: f64,
        authority: String,
        phase: String,
        pointerKind: String,
        lease: f64,
        operation: String,
        axis: String,
        originX: f64,
        originY: f64,
        freeTime: bool,
        focused: bool,
        active: bool,
        dragging: bool,
        canBegin: bool,
    }

    impl VerdantGestureSurfaceProjection {
        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn commandMode(&self) -> &str {
            self.commandMode.as_str()
        }

        pub fn disabled(&self) -> bool {
            self.disabled
        }

        pub fn attached(&self) -> bool {
            self.attached
        }

        pub fn threshold(&self) -> f64 {
            self.threshold
        }

        pub fn authority(&self) -> &str {
            self.authority.as_str()
        }

        pub fn phase(&self) -> &str {
            self.phase.as_str()
        }

        pub fn pointerKind(&self) -> &str {
            self.pointerKind.as_str()
        }

        pub fn lease(&self) -> f64 {
            self.lease
        }

        pub fn operation(&self) -> &str {
            self.operation.as_str()
        }

        pub fn axis(&self) -> &str {
            self.axis.as_str()
        }

        pub fn originX(&self) -> f64 {
            self.originX
        }

        pub fn originY(&self) -> f64 {
            self.originY
        }

        pub fn freeTime(&self) -> bool {
            self.freeTime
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

        pub fn canBegin(&self) -> bool {
            self.canBegin
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantGestureSurfaceSignal {
        contactStarted(VerdantGestureSurfaceData0),
        contactDragging(VerdantGestureSurfaceData1),
        contactFinished(VerdantGestureSurfaceData1),
        contactCanceled(VerdantGestureSurfaceData2),
        commandRequested(VerdantGestureSurfaceData3),
    }

    impl g::EventEmitter<VerdantGestureSurfaceSignal> for VerdantGestureSurface {}

    pub struct VerdantGestureSurface {
        props: VerdantGestureSurfaceProps,
        style_projection: Option<Box<dyn Fn(&VerdantGestureSurfaceProjection, &mut Sty)>>,
        field_0: String,
        field_1: String,
        field_2: f64,
        field_3: String,
        field_4: String,
        field_5: f64,
        field_6: f64,
        field_7: bool,
        field_8: bool,
        publication: p::PublicationQueue<VerdantGestureSurfaceCommand>,
    }

    pub struct VerdantGestureSurfaceActions<'a, 'app> {
        owner: &'a mut VerdantGestureSurface,
        cx: &'a mut Cx<'app, VerdantGestureSurface>,
    }

    impl VerdantGestureSurfaceActions<'_, '_> {
        pub fn begin(
            &mut self,
            arg_0: String,
            arg_1: f64,
            arg_2: f64,
            arg_3: f64,
        ) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantGestureSurfaceCommand::Action27(arg_0, arg_1, arg_2, arg_3),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn sample(&mut self, arg_0: String, arg_1: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantGestureSurfaceCommand::Action28(arg_0, arg_1),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn setIntent(&mut self, arg_0: String, arg_1: String, arg_2: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantGestureSurfaceCommand::Action29(arg_0, arg_1, arg_2),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn finish(&mut self, arg_0: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantGestureSurfaceCommand::Action30(arg_0), __pui_c)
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
                    __pui_v.__pui_submit(VerdantGestureSurfaceCommand::Action31(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn emitCommand(&mut self, arg_0: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantGestureSurfaceCommand::Action32(arg_0), __pui_c)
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
                    __pui_v.__pui_submit(VerdantGestureSurfaceCommand::Action33(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }
    }

    enum VerdantGestureSurfaceCommand {
        Props(VerdantGestureSurfaceProps),
        Action27(String, f64, f64, f64),
        Action28(String, bool),
        Action29(String, String, bool),
        Action30(String),
        Action31(String),
        Action32(String),
        Action33(bool),
    }

    impl VerdantGestureSurface {
        pub fn new(props: VerdantGestureSurfaceProps) -> Self {
            let field_0 = String::from("idle");
            let field_1 = String::from("");
            let field_2 = 0.0;
            let field_3 = String::from("");
            let field_4 = String::from("");
            let field_5 = 0.0;
            let field_6 = 0.0;
            let field_7 = false;
            let field_8 = false;
            Self {
                props,
                style_projection: None,
                field_0,
                field_1,
                field_2,
                field_3,
                field_4,
                field_5,
                field_6,
                field_7,
                field_8,
                publication: p::PublicationQueue::new(),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&VerdantGestureSurfaceProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantGestureSurfaceProjection {
            VerdantGestureSurfaceProjection {
                label: String::from(self.props.label.as_str()),
                commandMode: String::from(self.props.commandMode.as_str()),
                disabled: self.props.disabled,
                attached: self.props.attached,
                threshold: self.props.threshold,
                authority: String::from(self.props.authority.as_str()),
                phase: String::from(self.field_0.as_str()),
                pointerKind: String::from(self.field_1.as_str()),
                lease: self.field_2,
                operation: String::from(self.field_3.as_str()),
                axis: String::from(self.field_4.as_str()),
                originX: self.field_5,
                originY: self.field_6,
                freeTime: self.field_7,
                focused: self.field_8,
                active: Self::__pui_fn_9(self.field_0.as_str()),
                dragging: Self::__pui_fn_10(self.field_0.as_str()),
                canBegin: Self::__pui_fn_11(
                    self.props.attached,
                    self.props.disabled,
                    self.field_0.as_str(),
                ),
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantGestureSurfaceProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantGestureSurfaceCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantGestureSurfaceActions<'a, 'app> {
            VerdantGestureSurfaceActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantGestureSurfaceCommand,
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
            cmd: VerdantGestureSurfaceCommand,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            match cmd {
                VerdantGestureSurfaceCommand::Props(props) => {
                    let changed = self.props.label != props.label
                        || self.props.commandMode != props.commandMode
                        || self.props.disabled != props.disabled
                        || self.props.attached != props.attached
                        || p::diff_f64(self.props.threshold, props.threshold)
                        || self.props.authority != props.authority;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantGestureSurfaceCommand::Action27(arg_0, arg_1, arg_2, arg_3) => {
                    self.__pui_action_27(cx, arg_0, arg_1, arg_2, arg_3)
                }
                VerdantGestureSurfaceCommand::Action28(arg_0, arg_1) => {
                    self.__pui_action_28(cx, arg_0, arg_1)
                }
                VerdantGestureSurfaceCommand::Action29(arg_0, arg_1, arg_2) => {
                    self.__pui_action_29(cx, arg_0, arg_1, arg_2)
                }
                VerdantGestureSurfaceCommand::Action30(arg_0) => self.__pui_action_30(cx, arg_0),
                VerdantGestureSurfaceCommand::Action31(arg_0) => self.__pui_action_31(cx, arg_0),
                VerdantGestureSurfaceCommand::Action32(arg_0) => self.__pui_action_32(cx, arg_0),
                VerdantGestureSurfaceCommand::Action33(arg_0) => self.__pui_action_33(cx, arg_0),
            }
        }

        fn __pui_action_27(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: String,
            arg_1: f64,
            arg_2: f64,
            arg_3: f64,
        ) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut pending_4 = p::PendingWrite::new(&self.field_4);
            let mut pending_5 = p::PendingWrite::new(&self.field_5);
            let mut pending_6 = p::PendingWrite::new(&self.field_6);
            let mut pending_7 = p::PendingWrite::new(&self.field_7);
            let mut effect_1: Option<(VerdantGestureSurfaceData0,)> = None;
            if !self.props.attached || self.props.disabled || pending_0.read().as_str() != "idle" {
                return ActionOutcome::Committed;
            }
            pending_0.write(String::from("pressed"));
            pending_1.write(String::from(arg_0.as_str()));
            pending_2.write(arg_1);
            pending_3.write(String::from(""));
            pending_4.write(String::from(""));
            pending_5.write(arg_2);
            pending_6.write(arg_3);
            pending_7.write(false);
            effect_1 = Some((VerdantGestureSurfaceData0 {
                pointerKind: arg_0,
                lease: arg_1,
                x: arg_2,
                y: arg_3,
            },));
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
                changed |= p::diff_f64(self.field_2, next);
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
            if let Some(next) = pending_6.finish() {
                changed |= p::diff_f64(self.field_6, next);
                self.field_6 = next;
            }
            if let Some(next) = pending_7.finish() {
                changed |= self.field_7 != next;
                self.field_7 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantGestureSurfaceSignal::contactStarted(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_28(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: String,
            arg_1: bool,
        ) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut effect_1: Option<(VerdantGestureSurfaceData1,)> = None;
            if !self.props.attached || self.props.disabled {
                return ActionOutcome::Committed;
            }
            let local_2: String = String::from(pending_0.read().as_str());
            if local_2.as_str() == "idle" || self.field_1.as_str() != arg_0.as_str() {
                return ActionOutcome::Committed;
            }
            if local_2.as_str() == "pressed" && !arg_1 {
                return ActionOutcome::Committed;
            }
            if local_2.as_str() != "dragging" {
                pending_0.write(String::from("dragging"));
                effect_1 = Some((VerdantGestureSurfaceData1 {
                    pointerKind: arg_0,
                    lease: self.field_2,
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_3) = effect_1.take() {
                cx.emit(VerdantGestureSurfaceSignal::contactDragging(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_29(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: String,
            arg_1: String,
            arg_2: bool,
        ) -> ActionOutcome {
            let __prev_3 = self.field_3.clone();
            let __prev_4 = self.field_4.clone();
            let __prev_7 = self.field_7;
            self.field_3 = arg_0;
            self.field_4 = arg_1;
            self.field_7 = arg_2;
            if __prev_3 != self.field_3 || __prev_4 != self.field_4 || __prev_7 != self.field_7 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_30(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut pending_4 = p::PendingWrite::new(&self.field_4);
            let mut pending_7 = p::PendingWrite::new(&self.field_7);
            let mut effect_1: Option<(VerdantGestureSurfaceData1,)> = None;
            let local_2: String = String::from(pending_0.read().as_str());
            if local_2.as_str() == "idle" || pending_1.read().as_str() != arg_0.as_str() {
                return ActionOutcome::Committed;
            }
            let local_3: f64 = *pending_2.read();
            pending_0.write(String::from("idle"));
            pending_1.write(String::from(""));
            pending_2.write(0.0);
            pending_3.write(String::from(""));
            pending_4.write(String::from(""));
            pending_7.write(false);
            effect_1 = Some((VerdantGestureSurfaceData1 {
                pointerKind: arg_0,
                lease: local_3,
            },));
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
                changed |= p::diff_f64(self.field_2, next);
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
            if let Some(next) = pending_7.finish() {
                changed |= self.field_7 != next;
                self.field_7 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_4) = effect_1.take() {
                cx.emit(VerdantGestureSurfaceSignal::contactFinished(prepared_4.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_31(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut pending_4 = p::PendingWrite::new(&self.field_4);
            let mut pending_7 = p::PendingWrite::new(&self.field_7);
            let mut effect_1: Option<(VerdantGestureSurfaceData2,)> = None;
            let local_2: bool = pending_0.read().as_str() != "idle";
            let local_3: f64 = *pending_2.read();
            pending_0.write(String::from("idle"));
            pending_1.write(String::from(""));
            pending_2.write(0.0);
            pending_3.write(String::from(""));
            pending_4.write(String::from(""));
            pending_7.write(false);
            if local_2 {
                effect_1 = Some((VerdantGestureSurfaceData2 {
                    lease: local_3,
                    reason: arg_0,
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
                changed |= p::diff_f64(self.field_2, next);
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
            if let Some(next) = pending_7.finish() {
                changed |= self.field_7 != next;
                self.field_7 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_4) = effect_1.take() {
                cx.emit(VerdantGestureSurfaceSignal::contactCanceled(prepared_4.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_32(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut effect_1: Option<(VerdantGestureSurfaceData3,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantGestureSurfaceData3 { command: arg_0 },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantGestureSurfaceSignal::commandRequested(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_33(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let __prev_8 = self.field_8;
            self.field_8 = arg_0;
            if __prev_8 != self.field_8 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_fn_9(f0: &str) -> bool {
            f0 != "idle"
        }

        fn __pui_fn_10(f0: &str) -> bool {
            f0 == "dragging"
        }

        fn __pui_fn_11(p3: bool, p2: bool, f0: &str) -> bool {
            p3 && !p2 && f0 == "idle"
        }
    }

    impl g::Render for VerdantGestureSurface {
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
                ("VerdantGestureSurface/1", cx.entity_id()).into(),
                text_1,
            ));
            node
        }
    }
}

pub use self::__pui_generated::*;
