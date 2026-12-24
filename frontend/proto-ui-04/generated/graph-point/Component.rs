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
    pub struct VerdantGraphPointData0 {
        pub authority: String,
    }

    fn __pui_changed_0(l: &VerdantGraphPointData0, r: &VerdantGraphPointData0) -> bool {
        l.authority != r.authority
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantGraphPointData1 {
        pub authority: String,
        pub x: f64,
        pub y: f64,
    }

    fn __pui_changed_1(l: &VerdantGraphPointData1, r: &VerdantGraphPointData1) -> bool {
        l.authority != r.authority || p::diff_f64(l.x, r.x) || p::diff_f64(l.y, r.y)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantGraphPointData2 {
        pub authority: String,
        pub reset: bool,
        pub x: f64,
        pub y: f64,
    }

    fn __pui_changed_2(l: &VerdantGraphPointData2, r: &VerdantGraphPointData2) -> bool {
        l.authority != r.authority
            || l.reset != r.reset
            || p::diff_f64(l.x, r.x)
            || p::diff_f64(l.y, r.y)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantGraphPointData3 {
        pub authority: String,
        pub reason: String,
    }

    fn __pui_changed_3(l: &VerdantGraphPointData3, r: &VerdantGraphPointData3) -> bool {
        l.authority != r.authority || l.reason != r.reason
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantGraphPointData4 {
        pub authority: String,
        pub axis: String,
    }

    fn __pui_changed_4(l: &VerdantGraphPointData4, r: &VerdantGraphPointData4) -> bool {
        l.authority != r.authority || l.axis != r.axis
    }

    #[derive(Clone, Debug)]
    pub struct VerdantGraphPointProps {
        pub label: String,
        pub x: f64,
        pub y: f64,
        pub hasX: bool,
        pub hasY: bool,
        pub disabled: bool,
        pub authority: String,
    }

    impl VerdantGraphPointProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
                x: 0.5,
                y: 0.5,
                hasX: true,
                hasY: true,
                disabled: false,
                authority: String::from(""),
            }
        }
    }

    impl Default for VerdantGraphPointProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantGraphPointProjection {
        label: String,
        x: f64,
        y: f64,
        hasX: bool,
        hasY: bool,
        disabled: bool,
        authority: String,
        phase: String,
        previewX: f64,
        previewY: f64,
        axis: String,
        focused: bool,
        active: bool,
        activeValue: f64,
    }

    impl VerdantGraphPointProjection {
        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn x(&self) -> f64 {
            self.x
        }

        pub fn y(&self) -> f64 {
            self.y
        }

        pub fn hasX(&self) -> bool {
            self.hasX
        }

        pub fn hasY(&self) -> bool {
            self.hasY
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

        pub fn previewX(&self) -> f64 {
            self.previewX
        }

        pub fn previewY(&self) -> f64 {
            self.previewY
        }

        pub fn axis(&self) -> &str {
            self.axis.as_str()
        }

        pub fn focused(&self) -> bool {
            self.focused
        }

        pub fn active(&self) -> bool {
            self.active
        }

        pub fn activeValue(&self) -> f64 {
            self.activeValue
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantGraphPointSignal {
        selected(VerdantGraphPointData0),
        valuePreview(VerdantGraphPointData1),
        valueCommit(VerdantGraphPointData2),
        interactionCancel(VerdantGraphPointData3),
        contextMenu(VerdantGraphPointData0),
        exactEntry(VerdantGraphPointData4),
    }

    impl g::EventEmitter<VerdantGraphPointSignal> for VerdantGraphPoint {}

    pub struct VerdantGraphPoint {
        props: VerdantGraphPointProps,
        style_projection: Option<Box<dyn Fn(&VerdantGraphPointProjection, &mut Sty)>>,
        field_0: String,
        field_1: f64,
        field_2: f64,
        field_3: String,
        field_4: bool,
        publication: p::PublicationQueue<VerdantGraphPointCommand>,
    }

    pub struct VerdantGraphPointActions<'a, 'app> {
        owner: &'a mut VerdantGraphPoint,
        cx: &'a mut Cx<'app, VerdantGraphPoint>,
    }

    impl VerdantGraphPointActions<'_, '_> {
        pub fn begin(&mut self, arg_0: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantGraphPointCommand::Action19(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn preview(&mut self, arg_0: f64, arg_1: f64, arg_2: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantGraphPointCommand::Action20(arg_0, arg_1, arg_2),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn propose(&mut self, arg_0: f64, arg_1: f64, arg_2: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantGraphPointCommand::Action21(arg_0, arg_1, arg_2),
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
                    __pui_v.__pui_submit(VerdantGraphPointCommand::Action22(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn switchAxis(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantGraphPointCommand::Action23, __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn setAxis(&mut self, arg_0: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantGraphPointCommand::Action24(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn syncIdle(&mut self, arg_0: f64, arg_1: f64) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantGraphPointCommand::Action25(arg_0, arg_1), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn requestContextMenu(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantGraphPointCommand::Action26, __pui_c)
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
                    __pui_v.__pui_submit(VerdantGraphPointCommand::Action27, __pui_c)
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
                    __pui_v.__pui_submit(VerdantGraphPointCommand::Action28(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }
    }

    enum VerdantGraphPointCommand {
        Props(VerdantGraphPointProps),
        Action19(bool),
        Action20(f64, f64, bool),
        Action21(f64, f64, bool),
        Action22(String),
        Action23,
        Action24(String),
        Action25(f64, f64),
        Action26,
        Action27,
        Action28(bool),
    }

    impl VerdantGraphPoint {
        pub fn new(props: VerdantGraphPointProps) -> Self {
            let field_0 = String::from("idle");
            let field_1 = props.x;
            let field_2 = props.y;
            let field_3 = Self::__pui_fn_3(props.hasY);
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
            s: impl Fn(&VerdantGraphPointProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantGraphPointProjection {
            VerdantGraphPointProjection {
                label: String::from(self.props.label.as_str()),
                x: self.props.x,
                y: self.props.y,
                hasX: self.props.hasX,
                hasY: self.props.hasY,
                disabled: self.props.disabled,
                authority: String::from(self.props.authority.as_str()),
                phase: String::from(self.field_0.as_str()),
                previewX: self.field_1,
                previewY: self.field_2,
                axis: String::from(self.field_3.as_str()),
                focused: self.field_4,
                active: Self::__pui_fn_5(self.field_0.as_str()),
                activeValue: Self::__pui_fn_6(self.field_3.as_str(), self.field_1, self.field_2),
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantGraphPointProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantGraphPointCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantGraphPointActions<'a, 'app> {
            VerdantGraphPointActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantGraphPointCommand,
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

        fn __pui_run(&mut self, cmd: VerdantGraphPointCommand, cx: &mut Cx<Self>) -> ActionOutcome {
            match cmd {
                VerdantGraphPointCommand::Props(props) => {
                    let changed = self.props.label != props.label
                        || p::diff_f64(self.props.x, props.x)
                        || p::diff_f64(self.props.y, props.y)
                        || self.props.hasX != props.hasX
                        || self.props.hasY != props.hasY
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
                VerdantGraphPointCommand::Action19(arg_0) => self.__pui_action_19(cx, arg_0),
                VerdantGraphPointCommand::Action20(arg_0, arg_1, arg_2) => {
                    self.__pui_action_20(cx, arg_0, arg_1, arg_2)
                }
                VerdantGraphPointCommand::Action21(arg_0, arg_1, arg_2) => {
                    self.__pui_action_21(cx, arg_0, arg_1, arg_2)
                }
                VerdantGraphPointCommand::Action22(arg_0) => self.__pui_action_22(cx, arg_0),
                VerdantGraphPointCommand::Action23 => self.__pui_action_23(cx),
                VerdantGraphPointCommand::Action24(arg_0) => self.__pui_action_24(cx, arg_0),
                VerdantGraphPointCommand::Action25(arg_0, arg_1) => {
                    self.__pui_action_25(cx, arg_0, arg_1)
                }
                VerdantGraphPointCommand::Action26 => self.__pui_action_26(cx),
                VerdantGraphPointCommand::Action27 => self.__pui_action_27(cx),
                VerdantGraphPointCommand::Action28(arg_0) => self.__pui_action_28(cx, arg_0),
            }
        }

        fn __pui_action_19(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut effect_1: Option<(VerdantGraphPointData0,)> = None;
            let mut effect_2: Option<(VerdantGraphPointData2,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            let local_3: String = String::from(self.props.authority.as_str());
            if !arg_0 {
                pending_0.write(String::from("pressed"));
            }
            effect_1 = Some((VerdantGraphPointData0 {
                authority: String::from(local_3.as_str()),
            },));
            if arg_0 {
                let local_4: f64 = self.props.x;
                let local_5: f64 = self.props.y;
                pending_0.write(String::from("idle"));
                pending_1.write(local_4);
                pending_2.write(local_5);
                effect_2 = Some((VerdantGraphPointData2 {
                    x: local_4,
                    y: local_5,
                    reset: true,
                    authority: local_3,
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
            if let Some(next) = pending_2.finish() {
                changed |= p::diff_f64(self.field_2, next);
                self.field_2 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_6) = effect_1.take() {
                cx.emit(VerdantGraphPointSignal::selected(prepared_6.0));
            }
            if let Some(prepared_7) = effect_2.take() {
                cx.emit(VerdantGraphPointSignal::valueCommit(prepared_7.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_20(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: f64,
            arg_2: bool,
        ) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut effect_1: Option<(VerdantGraphPointData1,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            let local_2: String = String::from(pending_0.read().as_str());
            if local_2.as_str() == "idle" {
                return ActionOutcome::Committed;
            }
            if local_2.as_str() == "pressed" && !arg_2 {
                return ActionOutcome::Committed;
            }
            pending_0.write(String::from("dragging"));
            pending_1.write(arg_0);
            pending_2.write(arg_1);
            effect_1 = Some((VerdantGraphPointData1 {
                x: arg_0,
                y: arg_1,
                authority: String::from(self.props.authority.as_str()),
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
            if let Some(next) = pending_2.finish() {
                changed |= p::diff_f64(self.field_2, next);
                self.field_2 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_3) = effect_1.take() {
                cx.emit(VerdantGraphPointSignal::valuePreview(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_21(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: f64,
            arg_2: bool,
        ) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut effect_1: Option<(VerdantGraphPointData2,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            pending_0.write(String::from("idle"));
            pending_1.write(self.props.x);
            pending_2.write(self.props.y);
            effect_1 = Some((VerdantGraphPointData2 {
                x: arg_0,
                y: arg_1,
                reset: arg_2,
                authority: String::from(self.props.authority.as_str()),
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
            if let Some(next) = pending_2.finish() {
                changed |= p::diff_f64(self.field_2, next);
                self.field_2 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantGraphPointSignal::valueCommit(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_22(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut effect_1: Option<(VerdantGraphPointData3,)> = None;
            let local_2: bool = pending_0.read().as_str() != "idle";
            pending_0.write(String::from("idle"));
            pending_1.write(self.props.x);
            pending_2.write(self.props.y);
            if local_2 {
                effect_1 = Some((VerdantGraphPointData3 {
                    authority: String::from(self.props.authority.as_str()),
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
            if let Some(next) = pending_2.finish() {
                changed |= p::diff_f64(self.field_2, next);
                self.field_2 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_3) = effect_1.take() {
                cx.emit(VerdantGraphPointSignal::interactionCancel(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_23(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let __prev_3 = self.field_3.clone();
            if self.props.disabled || !self.props.hasX || !self.props.hasY {
                return ActionOutcome::Committed;
            }
            self.field_3 = if self.field_3.as_str() == "x" {
                String::from("y")
            } else {
                String::from("x")
            };
            if __prev_3 != self.field_3 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_24(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let __prev_3 = self.field_3.clone();
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            if arg_0.as_str() == "x" && !self.props.hasX {
                return ActionOutcome::Committed;
            }
            if arg_0.as_str() == "y" && !self.props.hasY {
                return ActionOutcome::Committed;
            }
            self.field_3 = arg_0;
            if __prev_3 != self.field_3 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_25(&mut self, cx: &mut Cx<Self>, arg_0: f64, arg_1: f64) -> ActionOutcome {
            let __prev_1 = self.field_1;
            let __prev_2 = self.field_2;
            if self.field_0.as_str() == "idle" {
                self.field_1 = arg_0;
                self.field_2 = arg_1;
            }
            if p::diff_f64(__prev_1, self.field_1) || p::diff_f64(__prev_2, self.field_2) {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_26(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut effect_1: Option<(VerdantGraphPointData0,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantGraphPointData0 {
                authority: String::from(self.props.authority.as_str()),
            },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantGraphPointSignal::contextMenu(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_27(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut effect_1: Option<(VerdantGraphPointData4,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantGraphPointData4 {
                axis: String::from(self.field_3.as_str()),
                authority: String::from(self.props.authority.as_str()),
            },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantGraphPointSignal::exactEntry(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_28(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let __prev_4 = self.field_4;
            self.field_4 = arg_0;
            if __prev_4 != self.field_4 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_fn_3(p4: bool) -> String {
            if p4 {
                String::from("y")
            } else {
                String::from("x")
            }
        }

        fn __pui_fn_5(f0: &str) -> bool {
            f0 != "idle"
        }

        fn __pui_fn_6(f3: &str, f1: f64, f2: f64) -> f64 {
            if f3 == "x" {
                f1
            } else {
                f2
            }
        }
    }

    impl g::Render for VerdantGraphPoint {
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
                ("VerdantGraphPoint/1", cx.entity_id()).into(),
                text_1,
            ));
            node
        }
    }
}

pub use self::__pui_generated::*;
