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
    pub struct VerdantOverlayControlData0 {
        pub authority: String,
    }

    fn __pui_changed_0(l: &VerdantOverlayControlData0, r: &VerdantOverlayControlData0) -> bool {
        l.authority != r.authority
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantOverlayControlData1 {
        pub choice: f64,
        pub reason: String,
    }

    fn __pui_changed_1(l: &VerdantOverlayControlData1, r: &VerdantOverlayControlData1) -> bool {
        p::diff_f64(l.choice, r.choice) || l.reason != r.reason
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantOverlayControlData2 {
        pub authority: String,
        pub index: f64,
    }

    fn __pui_changed_2(l: &VerdantOverlayControlData2, r: &VerdantOverlayControlData2) -> bool {
        l.authority != r.authority || p::diff_f64(l.index, r.index)
    }

    #[derive(Clone, Debug)]
    pub struct VerdantOverlayControlProps {
        pub label: String,
        pub open: bool,
        pub trapFocus: bool,
        pub closeOnEscape: bool,
        pub closeOnOutsidePress: bool,
        pub hasDefaultChoice: bool,
        pub defaultChoice: f64,
        pub cancelChoice: f64,
        pub authority: String,
    }

    impl VerdantOverlayControlProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
                open: true,
                trapFocus: true,
                closeOnEscape: true,
                closeOnOutsidePress: false,
                hasDefaultChoice: false,
                defaultChoice: 0.0,
                cancelChoice: 0.0,
                authority: String::from(""),
            }
        }
    }

    impl Default for VerdantOverlayControlProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantOverlayControlProjection {
        label: String,
        open: bool,
        trapFocus: bool,
        closeOnEscape: bool,
        closeOnOutsidePress: bool,
        hasDefaultChoice: bool,
        defaultChoice: f64,
        cancelChoice: f64,
        authority: String,
        wasOpen: bool,
        retired: bool,
        hasLastChoice: bool,
        lastChoice: f64,
        interactive: bool,
    }

    impl VerdantOverlayControlProjection {
        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn open(&self) -> bool {
            self.open
        }

        pub fn trapFocus(&self) -> bool {
            self.trapFocus
        }

        pub fn closeOnEscape(&self) -> bool {
            self.closeOnEscape
        }

        pub fn closeOnOutsidePress(&self) -> bool {
            self.closeOnOutsidePress
        }

        pub fn hasDefaultChoice(&self) -> bool {
            self.hasDefaultChoice
        }

        pub fn defaultChoice(&self) -> f64 {
            self.defaultChoice
        }

        pub fn cancelChoice(&self) -> f64 {
            self.cancelChoice
        }

        pub fn authority(&self) -> &str {
            self.authority.as_str()
        }

        pub fn wasOpen(&self) -> bool {
            self.wasOpen
        }

        pub fn retired(&self) -> bool {
            self.retired
        }

        pub fn hasLastChoice(&self) -> bool {
            self.hasLastChoice
        }

        pub fn lastChoice(&self) -> f64 {
            self.lastChoice
        }

        pub fn interactive(&self) -> bool {
            self.interactive
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantOverlayControlSignal {
        opened(VerdantOverlayControlData0),
        closed(VerdantOverlayControlData0),
        dismissRequested(VerdantOverlayControlData1),
        responded(VerdantOverlayControlData2),
    }

    impl g::EventEmitter<VerdantOverlayControlSignal> for VerdantOverlayControl {}

    pub struct VerdantOverlayControl {
        props: VerdantOverlayControlProps,
        style_projection: Option<Box<dyn Fn(&VerdantOverlayControlProjection, &mut Sty)>>,
        field_0: bool,
        field_1: bool,
        field_2: bool,
        field_3: f64,
        publication: p::PublicationQueue<VerdantOverlayControlCommand>,
    }

    pub struct VerdantOverlayControlActions<'a, 'app> {
        owner: &'a mut VerdantOverlayControl,
        cx: &'a mut Cx<'app, VerdantOverlayControl>,
    }

    impl VerdantOverlayControlActions<'_, '_> {
        pub fn syncOpen(&mut self, arg_0: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantOverlayControlCommand::Action18(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn choose(&mut self, arg_0: f64, arg_1: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantOverlayControlCommand::Action19(arg_0, arg_1),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn cancel(&mut self, arg_0: String, arg_1: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantOverlayControlCommand::Action20(arg_0, arg_1),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn submit(&mut self, arg_0: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantOverlayControlCommand::Action21(arg_0), __pui_c)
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
                    __pui_v.__pui_submit(VerdantOverlayControlCommand::Action22, __pui_c)
                },
                |_, _| {},
            )
        }
    }

    enum VerdantOverlayControlCommand {
        Props(VerdantOverlayControlProps),
        Action18(bool),
        Action19(f64, String),
        Action20(String, String),
        Action21(String),
        Action22,
    }

    impl VerdantOverlayControl {
        pub fn new(props: VerdantOverlayControlProps) -> Self {
            let field_0 = false;
            let field_1 = false;
            let field_2 = false;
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
            s: impl Fn(&VerdantOverlayControlProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantOverlayControlProjection {
            VerdantOverlayControlProjection {
                label: String::from(self.props.label.as_str()),
                open: self.props.open,
                trapFocus: self.props.trapFocus,
                closeOnEscape: self.props.closeOnEscape,
                closeOnOutsidePress: self.props.closeOnOutsidePress,
                hasDefaultChoice: self.props.hasDefaultChoice,
                defaultChoice: self.props.defaultChoice,
                cancelChoice: self.props.cancelChoice,
                authority: String::from(self.props.authority.as_str()),
                wasOpen: self.field_0,
                retired: self.field_1,
                hasLastChoice: self.field_2,
                lastChoice: self.field_3,
                interactive: Self::__pui_fn_4(self.props.open, self.field_1),
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantOverlayControlProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantOverlayControlCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantOverlayControlActions<'a, 'app> {
            VerdantOverlayControlActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantOverlayControlCommand,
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
            cmd: VerdantOverlayControlCommand,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            match cmd {
                VerdantOverlayControlCommand::Props(props) => {
                    let changed = self.props.label != props.label
                        || self.props.open != props.open
                        || self.props.trapFocus != props.trapFocus
                        || self.props.closeOnEscape != props.closeOnEscape
                        || self.props.closeOnOutsidePress != props.closeOnOutsidePress
                        || self.props.hasDefaultChoice != props.hasDefaultChoice
                        || p::diff_f64(self.props.defaultChoice, props.defaultChoice)
                        || p::diff_f64(self.props.cancelChoice, props.cancelChoice)
                        || self.props.authority != props.authority;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantOverlayControlCommand::Action18(arg_0) => self.__pui_action_18(cx, arg_0),
                VerdantOverlayControlCommand::Action19(arg_0, arg_1) => {
                    self.__pui_action_19(cx, arg_0, arg_1)
                }
                VerdantOverlayControlCommand::Action20(arg_0, arg_1) => {
                    self.__pui_action_20(cx, arg_0, arg_1)
                }
                VerdantOverlayControlCommand::Action21(arg_0) => self.__pui_action_21(cx, arg_0),
                VerdantOverlayControlCommand::Action22 => self.__pui_action_22(cx),
            }
        }

        fn __pui_action_18(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut effect_1: Option<(VerdantOverlayControlData0,)> = None;
            let mut effect_2: Option<(VerdantOverlayControlData0,)> = None;
            let local_3: bool = *pending_0.read();
            let local_4: String = String::from(self.props.authority.as_str());
            if arg_0 && !local_3 {
                pending_0.write(true);
                pending_1.write(false);
                pending_2.write(false);
                effect_1 = Some((VerdantOverlayControlData0 { authority: local_4 },));
            } else {
                if !arg_0 && local_3 {
                    pending_0.write(false);
                    pending_1.write(true);
                    effect_2 = Some((VerdantOverlayControlData0 { authority: local_4 },));
                }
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
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_5) = effect_1.take() {
                cx.emit(VerdantOverlayControlSignal::opened(prepared_5.0));
            }
            if let Some(prepared_6) = effect_2.take() {
                cx.emit(VerdantOverlayControlSignal::closed(prepared_6.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_19(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: String,
        ) -> ActionOutcome {
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut effect_1: Option<(VerdantOverlayControlData2,)> = None;
            if self.field_1 || self.props.authority.as_str() != arg_1.as_str() {
                return ActionOutcome::Committed;
            }
            pending_2.write(true);
            pending_3.write(arg_0);
            effect_1 = Some((VerdantOverlayControlData2 {
                index: arg_0,
                authority: arg_1,
            },));
            let mut changed = false;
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
                cx.emit(VerdantOverlayControlSignal::responded(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_20(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: String,
            arg_1: String,
        ) -> ActionOutcome {
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut effect_1: Option<(VerdantOverlayControlData1,)> = None;
            let mut effect_2: Option<(VerdantOverlayControlData2,)> = None;
            if self.field_1 || self.props.authority.as_str() != arg_1.as_str() {
                return ActionOutcome::Committed;
            }
            let local_3: f64 = self.props.cancelChoice;
            pending_2.write(true);
            pending_3.write(local_3);
            effect_1 = Some((VerdantOverlayControlData1 {
                reason: arg_0,
                choice: local_3,
            },));
            effect_2 = Some((VerdantOverlayControlData2 {
                index: local_3,
                authority: arg_1,
            },));
            let mut changed = false;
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
            if let Some(prepared_4) = effect_1.take() {
                cx.emit(VerdantOverlayControlSignal::dismissRequested(prepared_4.0));
            }
            if let Some(prepared_5) = effect_2.take() {
                cx.emit(VerdantOverlayControlSignal::responded(prepared_5.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_21(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut effect_1: Option<(VerdantOverlayControlData2,)> = None;
            if self.field_1 || self.props.authority.as_str() != arg_0.as_str() {
                return ActionOutcome::Committed;
            }
            if !self.props.hasDefaultChoice {
                return ActionOutcome::Committed;
            }
            let local_2: f64 = self.props.defaultChoice;
            pending_2.write(true);
            pending_3.write(local_2);
            effect_1 = Some((VerdantOverlayControlData2 {
                index: local_2,
                authority: arg_0,
            },));
            let mut changed = false;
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
                cx.emit(VerdantOverlayControlSignal::responded(prepared_3.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_22(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut effect_1: Option<(VerdantOverlayControlData0,)> = None;
            pending_1.write(true);
            if *pending_0.read() {
                pending_0.write(false);
                effect_1 = Some((VerdantOverlayControlData0 {
                    authority: String::from(self.props.authority.as_str()),
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_1.finish() {
                changed |= self.field_1 != next;
                self.field_1 = next;
            }
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantOverlayControlSignal::closed(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_fn_4(p1: bool, f1: bool) -> bool {
            p1 && !f1
        }
    }

    impl g::Render for VerdantOverlayControl {
        fn render(&mut self, _window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let text_1 = Str::from(self.props.label.as_str());
            let mut node = g::div()
                .id(("VerdantOverlayControl", cx.entity_id()))
                .role(g::Role::Section);
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.child(g::Text::new(
                ("VerdantOverlayControl/1", cx.entity_id()).into(),
                text_1,
            ));
            node
        }
    }
}

pub use self::__pui_generated::*;
