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
    pub struct VerdantDragSourceData0 {
        pub generation: f64,
        pub token: f64,
    }

    fn __pui_changed_0(l: &VerdantDragSourceData0, r: &VerdantDragSourceData0) -> bool {
        p::diff_f64(l.generation, r.generation) || p::diff_f64(l.token, r.token)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantDragSourceData1 {
        pub token: f64,
    }

    fn __pui_changed_1(l: &VerdantDragSourceData1, r: &VerdantDragSourceData1) -> bool {
        p::diff_f64(l.token, r.token)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantDragSourceData2 {
        pub reason: String,
        pub token: f64,
    }

    fn __pui_changed_2(l: &VerdantDragSourceData2, r: &VerdantDragSourceData2) -> bool {
        l.reason != r.reason || p::diff_f64(l.token, r.token)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantDragSourceData3 {
        pub label: String,
    }

    fn __pui_changed_3(l: &VerdantDragSourceData3, r: &VerdantDragSourceData3) -> bool {
        l.label != r.label
    }

    #[derive(Clone, Debug)]
    pub struct VerdantDragSourceProps {
        pub label: String,
        pub disabled: bool,
        pub authority: String,
    }

    impl VerdantDragSourceProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
                disabled: false,
                authority: String::from(""),
            }
        }
    }

    impl Default for VerdantDragSourceProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantDragSourceProjection {
        label: String,
        disabled: bool,
        authority: String,
        live: bool,
        activeToken: f64,
        leaseAuthority: String,
        leaseGeneration: f64,
        dragging: bool,
        canBegin: bool,
        canChoose: bool,
    }

    impl VerdantDragSourceProjection {
        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn disabled(&self) -> bool {
            self.disabled
        }

        pub fn authority(&self) -> &str {
            self.authority.as_str()
        }

        pub fn live(&self) -> bool {
            self.live
        }

        pub fn activeToken(&self) -> f64 {
            self.activeToken
        }

        pub fn leaseAuthority(&self) -> &str {
            self.leaseAuthority.as_str()
        }

        pub fn leaseGeneration(&self) -> f64 {
            self.leaseGeneration
        }

        pub fn dragging(&self) -> bool {
            self.dragging
        }

        pub fn canBegin(&self) -> bool {
            self.canBegin
        }

        pub fn canChoose(&self) -> bool {
            self.canChoose
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantDragSourceSignal {
        dragStarted(VerdantDragSourceData0),
        dragAccepted(VerdantDragSourceData1),
        dragEnded(VerdantDragSourceData2),
        chooserRequested(VerdantDragSourceData3),
    }

    impl g::EventEmitter<VerdantDragSourceSignal> for VerdantDragSource {}

    pub struct VerdantDragSource {
        props: VerdantDragSourceProps,
        style_projection: Option<Box<dyn Fn(&VerdantDragSourceProjection, &mut Sty)>>,
        field_0: bool,
        field_1: f64,
        field_2: String,
        field_3: f64,
        publication: p::PublicationQueue<VerdantDragSourceCommand>,
    }

    pub struct VerdantDragSourceActions<'a, 'app> {
        owner: &'a mut VerdantDragSource,
        cx: &'a mut Cx<'app, VerdantDragSource>,
    }

    impl VerdantDragSourceActions<'_, '_> {
        pub fn begin(&mut self, arg_0: f64, arg_1: f64, arg_2: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantDragSourceCommand::Action14(arg_0, arg_1, arg_2),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn accept(&mut self, arg_0: f64, arg_1: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantDragSourceCommand::Action15(arg_0, arg_1), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn end(&mut self, arg_0: f64, arg_1: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantDragSourceCommand::Action16(arg_0, arg_1), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn invalidateAuthority(&mut self, arg_0: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantDragSourceCommand::Action17(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn triggerChooser(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantDragSourceCommand::Action18, __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn retire(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantDragSourceCommand::Action19, __pui_c)
                },
                |_, _| {},
            )
        }
    }

    enum VerdantDragSourceCommand {
        Props(VerdantDragSourceProps),
        Action14(f64, f64, String),
        Action15(f64, String),
        Action16(f64, String),
        Action17(String),
        Action18,
        Action19,
    }

    impl VerdantDragSource {
        pub fn new(props: VerdantDragSourceProps) -> Self {
            let field_0 = true;
            let field_1 = 0.0;
            let field_2 = String::from("");
            let field_3 = 0.0;
            Self {
                props,
                style_projection: None,
                field_0,
                field_1,
                field_2,
                field_3,
                publication: p::PublicationQueue::new(),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&VerdantDragSourceProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantDragSourceProjection {
            VerdantDragSourceProjection {
                label: String::from(self.props.label.as_str()),
                disabled: self.props.disabled,
                authority: String::from(self.props.authority.as_str()),
                live: self.field_0,
                activeToken: self.field_1,
                leaseAuthority: String::from(self.field_2.as_str()),
                leaseGeneration: self.field_3,
                dragging: Self::__pui_fn_4(self.field_1),
                canBegin: Self::__pui_fn_5(self.field_0, self.props.disabled, self.field_1),
                canChoose: Self::__pui_fn_6(self.field_0, self.props.disabled),
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantDragSourceProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantDragSourceCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantDragSourceActions<'a, 'app> {
            VerdantDragSourceActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantDragSourceCommand,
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

        fn __pui_run(&mut self, cmd: VerdantDragSourceCommand, cx: &mut Cx<Self>) -> ActionOutcome {
            match cmd {
                VerdantDragSourceCommand::Props(props) => {
                    let changed = self.props.label != props.label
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
                VerdantDragSourceCommand::Action14(arg_0, arg_1, arg_2) => {
                    self.__pui_action_14(cx, arg_0, arg_1, arg_2)
                }
                VerdantDragSourceCommand::Action15(arg_0, arg_1) => {
                    self.__pui_action_15(cx, arg_0, arg_1)
                }
                VerdantDragSourceCommand::Action16(arg_0, arg_1) => {
                    self.__pui_action_16(cx, arg_0, arg_1)
                }
                VerdantDragSourceCommand::Action17(arg_0) => self.__pui_action_17(cx, arg_0),
                VerdantDragSourceCommand::Action18 => self.__pui_action_18(cx),
                VerdantDragSourceCommand::Action19 => self.__pui_action_19(cx),
            }
        }

        fn __pui_action_14(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: f64,
            arg_2: String,
        ) -> ActionOutcome {
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut effect_1: Option<(VerdantDragSourceData0,)> = None;
            if !self.field_0 || self.props.disabled || *pending_1.read() != 0.0 {
                return ActionOutcome::Committed;
            }
            if arg_0 == 0.0 {
                return ActionOutcome::Committed;
            }
            pending_1.write(arg_0);
            pending_2.write(arg_2);
            pending_3.write(arg_1);
            effect_1 = Some((VerdantDragSourceData0 {
                token: arg_0,
                generation: arg_1,
            },));
            let mut changed = false;
            if let Some(next) = pending_1.finish() {
                changed |= p::diff_f64(self.field_1, next);
                self.field_1 = next;
            }
            if let Some(next) = pending_2.finish() {
                changed |= self.field_2 != next;
                self.field_2 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= p::diff_f64(self.field_3, next);
                self.field_3 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantDragSourceSignal::dragStarted(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_15(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: String,
        ) -> ActionOutcome {
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut effect_1: Option<(VerdantDragSourceData1,)> = None;
            if !self.field_0 || *pending_1.read() != arg_0 || arg_0 == 0.0 {
                return ActionOutcome::Committed;
            }
            if pending_2.read().as_str() != arg_1.as_str()
                || self.props.authority.as_str() != arg_1.as_str()
            {
                return ActionOutcome::Committed;
            }
            pending_1.write(0.0);
            pending_2.write(String::from(""));
            pending_3.write(0.0);
            effect_1 = Some((VerdantDragSourceData1 { token: arg_0 },));
            let mut changed = false;
            if let Some(next) = pending_1.finish() {
                changed |= p::diff_f64(self.field_1, next);
                self.field_1 = next;
            }
            if let Some(next) = pending_2.finish() {
                changed |= self.field_2 != next;
                self.field_2 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= p::diff_f64(self.field_3, next);
                self.field_3 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantDragSourceSignal::dragAccepted(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_16(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: String,
        ) -> ActionOutcome {
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut effect_1: Option<(VerdantDragSourceData2,)> = None;
            if *pending_1.read() != arg_0 || arg_0 == 0.0 {
                return ActionOutcome::Committed;
            }
            pending_1.write(0.0);
            pending_2.write(String::from(""));
            pending_3.write(0.0);
            effect_1 = Some((VerdantDragSourceData2 {
                token: arg_0,
                reason: arg_1,
            },));
            let mut changed = false;
            if let Some(next) = pending_1.finish() {
                changed |= p::diff_f64(self.field_1, next);
                self.field_1 = next;
            }
            if let Some(next) = pending_2.finish() {
                changed |= self.field_2 != next;
                self.field_2 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= p::diff_f64(self.field_3, next);
                self.field_3 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantDragSourceSignal::dragEnded(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_17(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut effect_1: Option<(VerdantDragSourceData2,)> = None;
            let local_2: f64 = *pending_1.read();
            if local_2 == 0.0 || pending_2.read().as_str() == arg_0.as_str() {
                return ActionOutcome::Committed;
            }
            pending_1.write(0.0);
            pending_2.write(String::from(""));
            pending_3.write(0.0);
            effect_1 = Some((VerdantDragSourceData2 {
                token: local_2,
                reason: String::from("authority-changed"),
            },));
            let mut changed = false;
            if let Some(next) = pending_1.finish() {
                changed |= p::diff_f64(self.field_1, next);
                self.field_1 = next;
            }
            if let Some(next) = pending_2.finish() {
                changed |= self.field_2 != next;
                self.field_2 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= p::diff_f64(self.field_3, next);
                self.field_3 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_3) = effect_1.take() {
                cx.emit(VerdantDragSourceSignal::dragEnded(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_18(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut effect_1: Option<(VerdantDragSourceData3,)> = None;
            if !self.field_0 || self.props.disabled {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantDragSourceData3 {
                label: String::from(self.props.label.as_str()),
            },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantDragSourceSignal::chooserRequested(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_19(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut effect_1: Option<(VerdantDragSourceData2,)> = None;
            pending_0.write(false);
            let local_2: f64 = *pending_1.read();
            if local_2 != 0.0 {
                pending_1.write(0.0);
                pending_2.write(String::from(""));
                pending_3.write(0.0);
                effect_1 = Some((VerdantDragSourceData2 {
                    token: local_2,
                    reason: String::from("retired"),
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
                changed |= self.field_2 != next;
                self.field_2 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= p::diff_f64(self.field_3, next);
                self.field_3 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_3) = effect_1.take() {
                cx.emit(VerdantDragSourceSignal::dragEnded(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_fn_4(f1: f64) -> bool {
            f1 != 0.0
        }

        fn __pui_fn_5(f0: bool, p1: bool, f1: f64) -> bool {
            f0 && !p1 && f1 == 0.0
        }

        fn __pui_fn_6(f0: bool, p1: bool) -> bool {
            f0 && !p1
        }
    }

    impl g::Render for VerdantDragSource {
        fn render(&mut self, _window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let text_1 = Str::from(self.props.label.as_str());
            let mut node = g::div()
                .id(("VerdantDragSource", cx.entity_id()))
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
                        __pui_v.__pui_submit(VerdantDragSourceCommand::Action18, __pui_c)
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
