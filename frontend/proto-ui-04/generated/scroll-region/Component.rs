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
    pub struct VerdantScrollRegionData0 {
        pub offsetX: f64,
        pub offsetY: f64,
    }

    fn __pui_changed_0(l: &VerdantScrollRegionData0, r: &VerdantScrollRegionData0) -> bool {
        p::diff_f64(l.offsetX, r.offsetX) || p::diff_f64(l.offsetY, r.offsetY)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantScrollRegionData1 {
        pub authority: String,
        pub index: f64,
    }

    fn __pui_changed_1(l: &VerdantScrollRegionData1, r: &VerdantScrollRegionData1) -> bool {
        l.authority != r.authority || p::diff_f64(l.index, r.index)
    }

    #[derive(Clone, Debug)]
    pub struct VerdantScrollRegionProps {
        pub label: String,
        pub axis: String,
        pub tabStop: bool,
    }

    impl VerdantScrollRegionProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
                axis: String::from("vertical"),
                tabStop: true,
            }
        }
    }

    impl Default for VerdantScrollRegionProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantScrollRegionProjection {
        label: String,
        axis: String,
        tabStop: bool,
        offsetX: f64,
        offsetY: f64,
        viewportRatio: f64,
        atStart: bool,
        atEnd: bool,
        hasReveal: bool,
        revealIndex: f64,
        revealAuthority: String,
        focused: bool,
        allowX: bool,
        allowY: bool,
    }

    impl VerdantScrollRegionProjection {
        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn axis(&self) -> &str {
            self.axis.as_str()
        }

        pub fn tabStop(&self) -> bool {
            self.tabStop
        }

        pub fn offsetX(&self) -> f64 {
            self.offsetX
        }

        pub fn offsetY(&self) -> f64 {
            self.offsetY
        }

        pub fn viewportRatio(&self) -> f64 {
            self.viewportRatio
        }

        pub fn atStart(&self) -> bool {
            self.atStart
        }

        pub fn atEnd(&self) -> bool {
            self.atEnd
        }

        pub fn hasReveal(&self) -> bool {
            self.hasReveal
        }

        pub fn revealIndex(&self) -> f64 {
            self.revealIndex
        }

        pub fn revealAuthority(&self) -> &str {
            self.revealAuthority.as_str()
        }

        pub fn focused(&self) -> bool {
            self.focused
        }

        pub fn allowX(&self) -> bool {
            self.allowX
        }

        pub fn allowY(&self) -> bool {
            self.allowY
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantScrollRegionSignal {
        scrolled(VerdantScrollRegionData0),
        revealRequested(VerdantScrollRegionData1),
    }

    impl g::EventEmitter<VerdantScrollRegionSignal> for VerdantScrollRegion {}

    pub struct VerdantScrollRegion {
        props: VerdantScrollRegionProps,
        style_projection: Option<Box<dyn Fn(&VerdantScrollRegionProjection, &mut Sty)>>,
        field_0: f64,
        field_1: f64,
        field_2: f64,
        field_3: bool,
        field_4: bool,
        field_5: bool,
        field_6: f64,
        field_7: String,
        field_8: bool,
        publication: p::PublicationQueue<VerdantScrollRegionCommand>,
    }

    pub struct VerdantScrollRegionActions<'a, 'app> {
        owner: &'a mut VerdantScrollRegion,
        cx: &'a mut Cx<'app, VerdantScrollRegion>,
    }

    impl VerdantScrollRegionActions<'_, '_> {
        pub fn syncMetrics(
            &mut self,
            arg_0: f64,
            arg_1: f64,
            arg_2: f64,
            arg_3: bool,
            arg_4: bool,
        ) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantScrollRegionCommand::Action23(arg_0, arg_1, arg_2, arg_3, arg_4),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn applyOffset(&mut self, arg_0: f64, arg_1: f64) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v
                        .__pui_submit(VerdantScrollRegionCommand::Action24(arg_0, arg_1), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn requestReveal(&mut self, arg_0: f64, arg_1: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v
                        .__pui_submit(VerdantScrollRegionCommand::Action25(arg_0, arg_1), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn clearReveal(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantScrollRegionCommand::Action26, __pui_c)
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
                    __pui_v.__pui_submit(VerdantScrollRegionCommand::Action27(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }
    }

    enum VerdantScrollRegionCommand {
        Props(VerdantScrollRegionProps),
        Action23(f64, f64, f64, bool, bool),
        Action24(f64, f64),
        Action25(f64, String),
        Action26,
        Action27(bool),
    }

    impl VerdantScrollRegion {
        pub fn new(props: VerdantScrollRegionProps) -> Self {
            let field_0 = 0.0;
            let field_1 = 0.0;
            let field_2 = 1.0;
            let field_3 = true;
            let field_4 = true;
            let field_5 = false;
            let field_6 = 0.0;
            let field_7 = String::from("");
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
            s: impl Fn(&VerdantScrollRegionProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantScrollRegionProjection {
            VerdantScrollRegionProjection {
                label: String::from(self.props.label.as_str()),
                axis: String::from(self.props.axis.as_str()),
                tabStop: self.props.tabStop,
                offsetX: self.field_0,
                offsetY: self.field_1,
                viewportRatio: self.field_2,
                atStart: self.field_3,
                atEnd: self.field_4,
                hasReveal: self.field_5,
                revealIndex: self.field_6,
                revealAuthority: String::from(self.field_7.as_str()),
                focused: self.field_8,
                allowX: Self::__pui_fn_9(self.props.axis.as_str()),
                allowY: Self::__pui_fn_10(self.props.axis.as_str()),
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantScrollRegionProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantScrollRegionCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantScrollRegionActions<'a, 'app> {
            VerdantScrollRegionActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantScrollRegionCommand,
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
            cmd: VerdantScrollRegionCommand,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            match cmd {
                VerdantScrollRegionCommand::Props(props) => {
                    let changed = self.props.label != props.label
                        || self.props.axis != props.axis
                        || self.props.tabStop != props.tabStop;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantScrollRegionCommand::Action23(arg_0, arg_1, arg_2, arg_3, arg_4) => {
                    self.__pui_action_23(cx, arg_0, arg_1, arg_2, arg_3, arg_4)
                }
                VerdantScrollRegionCommand::Action24(arg_0, arg_1) => {
                    self.__pui_action_24(cx, arg_0, arg_1)
                }
                VerdantScrollRegionCommand::Action25(arg_0, arg_1) => {
                    self.__pui_action_25(cx, arg_0, arg_1)
                }
                VerdantScrollRegionCommand::Action26 => self.__pui_action_26(cx),
                VerdantScrollRegionCommand::Action27(arg_0) => self.__pui_action_27(cx, arg_0),
            }
        }

        fn __pui_action_23(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: f64,
            arg_2: f64,
            arg_3: bool,
            arg_4: bool,
        ) -> ActionOutcome {
            let __prev_0 = self.field_0;
            let __prev_1 = self.field_1;
            let __prev_2 = self.field_2;
            let __prev_3 = self.field_3;
            let __prev_4 = self.field_4;
            self.field_0 = arg_0;
            self.field_1 = arg_1;
            self.field_2 = arg_2;
            self.field_3 = arg_3;
            self.field_4 = arg_4;
            if p::diff_f64(__prev_0, self.field_0)
                || p::diff_f64(__prev_1, self.field_1)
                || p::diff_f64(__prev_2, self.field_2)
                || __prev_3 != self.field_3
                || __prev_4 != self.field_4
            {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_24(&mut self, cx: &mut Cx<Self>, arg_0: f64, arg_1: f64) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            pending_0.write(arg_0);
            pending_1.write(arg_1);
            let local_1: VerdantScrollRegionData0 = VerdantScrollRegionData0 {
                offsetX: arg_0,
                offsetY: arg_1,
            };
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= p::diff_f64(self.field_0, next);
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
            cx.emit(VerdantScrollRegionSignal::scrolled(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_25(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: String,
        ) -> ActionOutcome {
            let mut pending_5 = p::PendingWrite::new(&self.field_5);
            let mut pending_6 = p::PendingWrite::new(&self.field_6);
            let mut pending_7 = p::PendingWrite::new(&self.field_7);
            let mut effect_1: Option<(VerdantScrollRegionData1,)> = None;
            if *pending_5.read()
                && *pending_6.read() == arg_0
                && pending_7.read().as_str() == arg_1.as_str()
            {
                return ActionOutcome::Committed;
            }
            pending_5.write(true);
            pending_6.write(arg_0);
            pending_7.write(String::from(arg_1.as_str()));
            effect_1 = Some((VerdantScrollRegionData1 {
                index: arg_0,
                authority: arg_1,
            },));
            let mut changed = false;
            if let Some(next) = pending_5.finish() {
                changed |= self.field_5 != next;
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
                cx.emit(VerdantScrollRegionSignal::revealRequested(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_26(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let __prev_5 = self.field_5;
            let __prev_6 = self.field_6;
            let __prev_7 = self.field_7.clone();
            if !self.field_5 {
                return ActionOutcome::Committed;
            }
            self.field_5 = false;
            self.field_6 = 0.0;
            self.field_7 = String::from("");
            if __prev_5 != self.field_5
                || p::diff_f64(__prev_6, self.field_6)
                || __prev_7 != self.field_7
            {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_27(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let __prev_8 = self.field_8;
            self.field_8 = arg_0;
            if __prev_8 != self.field_8 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_fn_9(p1: &str) -> bool {
            p1 != "vertical"
        }

        fn __pui_fn_10(p1: &str) -> bool {
            p1 != "horizontal"
        }
    }

    impl g::Render for VerdantScrollRegion {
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
                ("VerdantScrollRegion/1", cx.entity_id()).into(),
                text_1,
            ));
            node
        }
    }
}

pub use self::__pui_generated::*;
