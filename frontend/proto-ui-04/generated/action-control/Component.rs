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
    pub struct VerdantActionControlData0 {
        pub origin: String,
        pub selected: bool,
    }

    fn __pui_changed_0(l: &VerdantActionControlData0, r: &VerdantActionControlData0) -> bool {
        l.origin != r.origin || l.selected != r.selected
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantActionControlData1 {
        pub label: String,
    }

    fn __pui_changed_1(l: &VerdantActionControlData1, r: &VerdantActionControlData1) -> bool {
        l.label != r.label
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantActionControlData2 {
        pub index: f64,
    }

    fn __pui_changed_2(l: &VerdantActionControlData2, r: &VerdantActionControlData2) -> bool {
        p::diff_f64(l.index, r.index)
    }

    #[derive(Clone, Debug)]
    pub struct VerdantActionControlProps {
        pub label: String,
        pub selected: bool,
        pub selectable: bool,
        pub disabled: bool,
        pub popupOpen: bool,
        pub tabStop: bool,
        pub authority: String,
    }

    impl VerdantActionControlProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
                selected: false,
                selectable: false,
                disabled: false,
                popupOpen: false,
                tabStop: true,
                authority: String::from(""),
            }
        }
    }

    impl Default for VerdantActionControlProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantActionControlProjection {
        label: String,
        selected: bool,
        selectable: bool,
        disabled: bool,
        pressed: bool,
        focused: bool,
        visualPressed: bool,
        proposedSelected: bool,
        effectiveTabStop: bool,
        activationCount: f64,
        authority: String,
    }

    impl VerdantActionControlProjection {
        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn selected(&self) -> bool {
            self.selected
        }

        pub fn selectable(&self) -> bool {
            self.selectable
        }

        pub fn disabled(&self) -> bool {
            self.disabled
        }

        pub fn pressed(&self) -> bool {
            self.pressed
        }

        pub fn focused(&self) -> bool {
            self.focused
        }

        pub fn visualPressed(&self) -> bool {
            self.visualPressed
        }

        pub fn proposedSelected(&self) -> bool {
            self.proposedSelected
        }

        pub fn effectiveTabStop(&self) -> bool {
            self.effectiveTabStop
        }

        pub fn activationCount(&self) -> f64 {
            self.activationCount
        }

        pub fn authority(&self) -> &str {
            self.authority.as_str()
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantActionControlSignal {
        activated(VerdantActionControlData0),
        contextMenu(VerdantActionControlData0),
        submitted(VerdantActionControlData1),
        navigated(VerdantActionControlData2),
    }

    impl g::EventEmitter<VerdantActionControlSignal> for VerdantActionControl {}

    pub struct VerdantActionControl {
        props: VerdantActionControlProps,
        style_projection: Option<Box<dyn Fn(&VerdantActionControlProjection, &mut Sty)>>,
        field_0: bool,
        field_1: bool,
        field_2: f64,
        publication: p::PublicationQueue<VerdantActionControlCommand>,
    }

    pub struct VerdantActionControlActions<'a, 'app> {
        owner: &'a mut VerdantActionControl,
        cx: &'a mut Cx<'app, VerdantActionControl>,
    }

    impl VerdantActionControlActions<'_, '_> {
        pub fn pointerDown(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantActionControlCommand::Action14, __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn pointerUp(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantActionControlCommand::Action15, __pui_c)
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
                    __pui_v.__pui_submit(VerdantActionControlCommand::Action16(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn activate(&mut self, arg_0: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantActionControlCommand::Action17(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn contextActivate(&mut self, arg_0: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantActionControlCommand::Action18(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn submit(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantActionControlCommand::Action19, __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn navigate(&mut self, arg_0: f64) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantActionControlCommand::Action20(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn reset(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantActionControlCommand::Action21, __pui_c)
                },
                |_, _| {},
            )
        }
    }

    enum VerdantActionControlCommand {
        Props(VerdantActionControlProps),
        Action14,
        Action15,
        Action16(bool),
        Action17(String),
        Action18(String),
        Action19,
        Action20(f64),
        Action21,
        Action22,
    }

    impl VerdantActionControl {
        pub fn new(props: VerdantActionControlProps) -> Self {
            let field_0 = false;
            let field_1 = false;
            let field_2 = 0.0;
            Self {
                props,
                style_projection: None,
                field_0,
                field_1,
                field_2,
                publication: p::PublicationQueue::new(),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&VerdantActionControlProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantActionControlProjection {
            VerdantActionControlProjection {
                label: String::from(self.props.label.as_str()),
                selected: self.props.selected,
                selectable: self.props.selectable,
                disabled: self.props.disabled,
                pressed: self.field_0,
                focused: self.field_1,
                visualPressed: Self::__pui_fn_3(
                    self.props.disabled,
                    self.field_0,
                    self.props.popupOpen,
                ),
                proposedSelected: Self::__pui_fn_4(self.props.selectable, self.props.selected),
                effectiveTabStop: Self::__pui_fn_5(self.props.tabStop, self.props.disabled),
                activationCount: self.field_2,
                authority: String::from(self.props.authority.as_str()),
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantActionControlProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantActionControlCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantActionControlActions<'a, 'app> {
            VerdantActionControlActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantActionControlCommand,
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
            cmd: VerdantActionControlCommand,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            match cmd {
                VerdantActionControlCommand::Props(props) => {
                    let changed = self.props.label != props.label
                        || self.props.selected != props.selected
                        || self.props.selectable != props.selectable
                        || self.props.disabled != props.disabled
                        || self.props.popupOpen != props.popupOpen
                        || self.props.tabStop != props.tabStop
                        || self.props.authority != props.authority;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantActionControlCommand::Action14 => self.__pui_action_14(cx),
                VerdantActionControlCommand::Action15 => self.__pui_action_15(cx),
                VerdantActionControlCommand::Action16(arg_0) => self.__pui_action_16(cx, arg_0),
                VerdantActionControlCommand::Action17(arg_0) => self.__pui_action_17(cx, arg_0),
                VerdantActionControlCommand::Action18(arg_0) => self.__pui_action_18(cx, arg_0),
                VerdantActionControlCommand::Action19 => self.__pui_action_19(cx),
                VerdantActionControlCommand::Action20(arg_0) => self.__pui_action_20(cx, arg_0),
                VerdantActionControlCommand::Action21 => self.__pui_action_21(cx),
                VerdantActionControlCommand::Action22 => self.__pui_action_22(cx),
            }
        }

        fn __pui_action_14(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let __prev_0 = self.field_0;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            self.field_0 = true;
            if __prev_0 != self.field_0 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_15(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let __prev_0 = self.field_0;
            if !self.field_0 {
                return ActionOutcome::Committed;
            }
            self.field_0 = false;
            if __prev_0 != self.field_0 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_16(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let __prev_1 = self.field_1;
            let __prev_0 = self.field_0;
            self.field_1 = arg_0;
            if !arg_0 && self.field_0 {
                self.field_0 = false;
            }
            if __prev_1 != self.field_1 || __prev_0 != self.field_0 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_17(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut effect_1: Option<(VerdantActionControlData0,)> = None;
            pending_0.write(false);
            if self.props.disabled {
                let mut changed = false;
                if let Some(next) = pending_0.finish() {
                    changed |= self.field_0 != next;
                    self.field_0 = next;
                }
                if changed {
                    p::begin_delivery(cx);
                    cx.notify();
                    self.publication.mark(cx, true, Self::__pui_resume);
                }
                return ActionOutcome::Committed;
            }
            let local_2: bool = self.props.selectable && !self.props.selected;
            pending_2.write(*pending_2.read() + 1.0);
            effect_1 = Some((VerdantActionControlData0 {
                origin: arg_0,
                selected: local_2,
            },));
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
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
                cx.emit(VerdantActionControlSignal::activated(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_18(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut effect_1: Option<(VerdantActionControlData0,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            let local_2: bool = self.props.selectable && !self.props.selected;
            effect_1 = Some((VerdantActionControlData0 {
                origin: arg_0,
                selected: local_2,
            },));
            p::begin_delivery(cx);
            if let Some(prepared_3) = effect_1.take() {
                cx.emit(VerdantActionControlSignal::contextMenu(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_19(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut effect_1: Option<(VerdantActionControlData1,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantActionControlData1 {
                label: String::from(self.props.label.as_str()),
            },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantActionControlSignal::submitted(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_20(&mut self, cx: &mut Cx<Self>, arg_0: f64) -> ActionOutcome {
            let mut effect_1: Option<(VerdantActionControlData2,)> = None;
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantActionControlData2 { index: arg_0 },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantActionControlSignal::navigated(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_21(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let __prev_0 = self.field_0;
            self.field_0 = false;
            if __prev_0 != self.field_0 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_22(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut effect_1: Option<(VerdantActionControlData0,)> = None;
            pending_0.write(false);
            if self.props.disabled {
                let mut changed = false;
                if let Some(next) = pending_0.finish() {
                    changed |= self.field_0 != next;
                    self.field_0 = next;
                }
                if changed {
                    p::begin_delivery(cx);
                    cx.notify();
                    self.publication.mark(cx, true, Self::__pui_resume);
                }
                return ActionOutcome::Committed;
            }
            let local_2: bool = self.props.selectable && !self.props.selected;
            pending_2.write(*pending_2.read() + 1.0);
            effect_1 = Some((VerdantActionControlData0 {
                origin: String::from("pointer"),
                selected: local_2,
            },));
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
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
                cx.emit(VerdantActionControlSignal::activated(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_fn_3(p3: bool, f0: bool, p4: bool) -> bool {
            !p3 && (f0 || p4)
        }

        fn __pui_fn_4(p2: bool, p1: bool) -> bool {
            p2 && !p1
        }

        fn __pui_fn_5(p5: bool, p3: bool) -> bool {
            p5 && !p3
        }
    }

    impl g::Render for VerdantActionControl {
        fn render(&mut self, _window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let text_1 = Str::from(self.props.label.as_str());
            let mut node = g::div()
                .id(("VerdantActionControl", cx.entity_id()))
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
                        __pui_v.__pui_submit(VerdantActionControlCommand::Action22, __pui_c)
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
