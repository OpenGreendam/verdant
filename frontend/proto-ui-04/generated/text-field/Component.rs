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
    pub struct VerdantTextFieldData0 {
        pub composing: bool,
        pub value: String,
    }

    fn __pui_changed_0(l: &VerdantTextFieldData0, r: &VerdantTextFieldData0) -> bool {
        l.composing != r.composing || l.value != r.value
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData1 {
        pub value: String,
    }

    fn __pui_changed_1(l: &VerdantTextFieldData1, r: &VerdantTextFieldData1) -> bool {
        l.value != r.value
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData2 {
        pub forward: bool,
        pub value: String,
    }

    fn __pui_changed_2(l: &VerdantTextFieldData2, r: &VerdantTextFieldData2) -> bool {
        l.forward != r.forward || l.value != r.value
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData3 {
        pub command: bool,
        pub key: String,
        pub shift: bool,
        pub value: String,
    }

    fn __pui_changed_3(l: &VerdantTextFieldData3, r: &VerdantTextFieldData3) -> bool {
        l.command != r.command || l.key != r.key || l.shift != r.shift || l.value != r.value
    }

    #[derive(Clone, Debug)]
    pub struct VerdantTextFieldProps {
        pub label: String,
        pub initialValue: String,
        pub readOnly: bool,
        pub disabled: bool,
        pub submitOnEnter: bool,
        pub cancelOnEscape: bool,
        pub advanceOnTab: bool,
        pub commitOnBlur: bool,
        pub searchNavigation: bool,
        pub hasNumeric: bool,
    }

    impl VerdantTextFieldProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
                initialValue: String::from(""),
                readOnly: false,
                disabled: false,
                submitOnEnter: false,
                cancelOnEscape: false,
                advanceOnTab: false,
                commitOnBlur: false,
                searchNavigation: false,
                hasNumeric: false,
            }
        }
    }

    impl Default for VerdantTextFieldProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantTextFieldProjection {
        label: String,
        readOnly: bool,
        disabled: bool,
        value: String,
        composing: bool,
        selStartUtf16: f64,
        selEndUtf16: f64,
        selectionReversed: bool,
        focused: bool,
        typingCoalescing: bool,
        isEmpty: bool,
        hasSelection: bool,
    }

    impl VerdantTextFieldProjection {
        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn readOnly(&self) -> bool {
            self.readOnly
        }

        pub fn disabled(&self) -> bool {
            self.disabled
        }

        pub fn value(&self) -> &str {
            self.value.as_str()
        }

        pub fn composing(&self) -> bool {
            self.composing
        }

        pub fn selStartUtf16(&self) -> f64 {
            self.selStartUtf16
        }

        pub fn selEndUtf16(&self) -> f64 {
            self.selEndUtf16
        }

        pub fn selectionReversed(&self) -> bool {
            self.selectionReversed
        }

        pub fn focused(&self) -> bool {
            self.focused
        }

        pub fn typingCoalescing(&self) -> bool {
            self.typingCoalescing
        }

        pub fn isEmpty(&self) -> bool {
            self.isEmpty
        }

        pub fn hasSelection(&self) -> bool {
            self.hasSelection
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantTextFieldSignal {
        changed(VerdantTextFieldData0),
        compositionEnded(VerdantTextFieldData1),
        submitted(VerdantTextFieldData1),
        canceled(VerdantTextFieldData1),
        advanced(VerdantTextFieldData2),
        blurred(VerdantTextFieldData1),
        navigated(VerdantTextFieldData3),
    }

    impl g::EventEmitter<VerdantTextFieldSignal> for VerdantTextField {}

    pub struct VerdantTextField {
        props: VerdantTextFieldProps,
        style_projection: Option<Box<dyn Fn(&VerdantTextFieldProjection, &mut Sty)>>,
        field_0: String,
        field_1: bool,
        field_2: f64,
        field_3: f64,
        field_4: bool,
        field_5: bool,
        field_6: bool,
        publication: p::PublicationQueue<VerdantTextFieldCommand>,
    }

    pub struct VerdantTextFieldActions<'a, 'app> {
        owner: &'a mut VerdantTextField,
        cx: &'a mut Cx<'app, VerdantTextField>,
    }

    impl VerdantTextFieldActions<'_, '_> {
        pub fn syncValue(
            &mut self,
            arg_0: String,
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
                        VerdantTextFieldCommand::Action19(arg_0, arg_1, arg_2, arg_3, arg_4),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn editText(
            &mut self,
            arg_0: String,
            arg_1: f64,
            arg_2: f64,
            arg_3: bool,
            arg_4: bool,
            arg_5: bool,
        ) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantTextFieldCommand::Action20(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn endComposition(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantTextFieldCommand::Action21, __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn setSelection(&mut self, arg_0: f64, arg_1: f64, arg_2: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantTextFieldCommand::Action22(arg_0, arg_1, arg_2),
                        __pui_c,
                    )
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
                    __pui_v.__pui_submit(VerdantTextFieldCommand::Action23(arg_0), __pui_c)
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
                    __pui_v.__pui_submit(VerdantTextFieldCommand::Action24, __pui_c)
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
                    __pui_v.__pui_submit(VerdantTextFieldCommand::Action25, __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn advance(&mut self, arg_0: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantTextFieldCommand::Action26(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn blur(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantTextFieldCommand::Action27, __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn navigate(&mut self, arg_0: String, arg_1: bool, arg_2: bool) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantTextFieldCommand::Action28(arg_0, arg_1, arg_2),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }
    }

    enum VerdantTextFieldCommand {
        Props(VerdantTextFieldProps),
        Action19(String, f64, f64, bool, bool),
        Action20(String, f64, f64, bool, bool, bool),
        Action21,
        Action22(f64, f64, bool),
        Action23(bool),
        Action24,
        Action25,
        Action26(bool),
        Action27,
        Action28(String, bool, bool),
    }

    impl VerdantTextField {
        pub fn new(props: VerdantTextFieldProps) -> Self {
            let field_0 = String::from(props.initialValue.as_str());
            let field_1 = false;
            let field_2 = 0.0;
            let field_3 = 0.0;
            let field_4 = false;
            let field_5 = false;
            let field_6 = false;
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
                publication: p::PublicationQueue::new(),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&VerdantTextFieldProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantTextFieldProjection {
            VerdantTextFieldProjection {
                label: String::from(self.props.label.as_str()),
                readOnly: self.props.readOnly,
                disabled: self.props.disabled,
                value: String::from(self.field_0.as_str()),
                composing: self.field_1,
                selStartUtf16: self.field_2,
                selEndUtf16: self.field_3,
                selectionReversed: self.field_4,
                focused: self.field_5,
                typingCoalescing: self.field_6,
                isEmpty: Self::__pui_fn_7(self.field_0.as_str()),
                hasSelection: Self::__pui_fn_8(self.field_2, self.field_3),
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantTextFieldProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantTextFieldCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantTextFieldActions<'a, 'app> {
            VerdantTextFieldActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantTextFieldCommand,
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

        fn __pui_run(&mut self, cmd: VerdantTextFieldCommand, cx: &mut Cx<Self>) -> ActionOutcome {
            match cmd {
                VerdantTextFieldCommand::Props(props) => {
                    let changed = self.props.label != props.label
                        || self.props.readOnly != props.readOnly
                        || self.props.disabled != props.disabled;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantTextFieldCommand::Action19(arg_0, arg_1, arg_2, arg_3, arg_4) => {
                    self.__pui_action_19(cx, arg_0, arg_1, arg_2, arg_3, arg_4)
                }
                VerdantTextFieldCommand::Action20(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5) => {
                    self.__pui_action_20(cx, arg_0, arg_1, arg_2, arg_3, arg_4, arg_5)
                }
                VerdantTextFieldCommand::Action21 => self.__pui_action_21(cx),
                VerdantTextFieldCommand::Action22(arg_0, arg_1, arg_2) => {
                    self.__pui_action_22(cx, arg_0, arg_1, arg_2)
                }
                VerdantTextFieldCommand::Action23(arg_0) => self.__pui_action_23(cx, arg_0),
                VerdantTextFieldCommand::Action24 => self.__pui_action_24(cx),
                VerdantTextFieldCommand::Action25 => self.__pui_action_25(cx),
                VerdantTextFieldCommand::Action26(arg_0) => self.__pui_action_26(cx, arg_0),
                VerdantTextFieldCommand::Action27 => self.__pui_action_27(cx),
                VerdantTextFieldCommand::Action28(arg_0, arg_1, arg_2) => {
                    self.__pui_action_28(cx, arg_0, arg_1, arg_2)
                }
            }
        }

        fn __pui_action_19(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: String,
            arg_1: f64,
            arg_2: f64,
            arg_3: bool,
            arg_4: bool,
        ) -> ActionOutcome {
            let __prev_0 = self.field_0.clone();
            let __prev_2 = self.field_2;
            let __prev_3 = self.field_3;
            let __prev_4 = self.field_4;
            let __prev_1 = self.field_1;
            let __prev_6 = self.field_6;
            self.field_0 = arg_0;
            self.field_2 = arg_1;
            self.field_3 = arg_2;
            self.field_4 = false;
            self.field_1 = arg_3;
            self.field_6 = arg_4;
            if __prev_0 != self.field_0
                || p::diff_f64(__prev_2, self.field_2)
                || p::diff_f64(__prev_3, self.field_3)
                || __prev_4 != self.field_4
                || __prev_1 != self.field_1
                || __prev_6 != self.field_6
            {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_20(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: String,
            arg_1: f64,
            arg_2: f64,
            arg_3: bool,
            arg_4: bool,
            arg_5: bool,
        ) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut pending_4 = p::PendingWrite::new(&self.field_4);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut pending_6 = p::PendingWrite::new(&self.field_6);
            let mut effect_1: Option<(VerdantTextFieldData1,)> = None;
            let mut effect_2: Option<(VerdantTextFieldData0,)> = None;
            if self.props.disabled || self.props.readOnly {
                return ActionOutcome::Committed;
            }
            pending_0.write(String::from(arg_0.as_str()));
            pending_2.write(arg_1);
            pending_3.write(arg_2);
            pending_4.write(false);
            pending_1.write(arg_3);
            pending_6.write(arg_5);
            if arg_4 {
                effect_1 = Some((VerdantTextFieldData1 {
                    value: String::from(arg_0.as_str()),
                },));
            }
            effect_2 = Some((VerdantTextFieldData0 {
                value: arg_0,
                composing: arg_3,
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
            if let Some(next) = pending_3.finish() {
                changed |= p::diff_f64(self.field_3, next);
                self.field_3 = next;
            }
            if let Some(next) = pending_4.finish() {
                changed |= self.field_4 != next;
                self.field_4 = next;
            }
            if let Some(next) = pending_1.finish() {
                changed |= self.field_1 != next;
                self.field_1 = next;
            }
            if let Some(next) = pending_6.finish() {
                changed |= self.field_6 != next;
                self.field_6 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_3) = effect_1.take() {
                cx.emit(VerdantTextFieldSignal::compositionEnded(prepared_3.0));
            }
            if let Some(prepared_4) = effect_2.take() {
                cx.emit(VerdantTextFieldSignal::changed(prepared_4.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_21(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut effect_1: Option<(VerdantTextFieldData1,)> = None;
            if !*pending_1.read() {
                return ActionOutcome::Committed;
            }
            pending_1.write(false);
            effect_1 = Some((VerdantTextFieldData1 {
                value: String::from(self.field_0.as_str()),
            },));
            let mut changed = false;
            if let Some(next) = pending_1.finish() {
                changed |= self.field_1 != next;
                self.field_1 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantTextFieldSignal::compositionEnded(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_22(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: f64,
            arg_2: bool,
        ) -> ActionOutcome {
            let __prev_2 = self.field_2;
            let __prev_3 = self.field_3;
            let __prev_4 = self.field_4;
            self.field_2 = arg_0;
            self.field_3 = arg_1;
            self.field_4 = arg_2;
            if p::diff_f64(__prev_2, self.field_2)
                || p::diff_f64(__prev_3, self.field_3)
                || __prev_4 != self.field_4
            {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_23(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let __prev_5 = self.field_5;
            self.field_5 = arg_0;
            if __prev_5 != self.field_5 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_24(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let local_1: VerdantTextFieldData1 = VerdantTextFieldData1 {
                value: String::from(self.field_0.as_str()),
            };
            p::begin_delivery(cx);
            cx.emit(VerdantTextFieldSignal::submitted(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_25(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let local_1: VerdantTextFieldData1 = VerdantTextFieldData1 {
                value: String::from(self.field_0.as_str()),
            };
            p::begin_delivery(cx);
            cx.emit(VerdantTextFieldSignal::canceled(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_26(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let local_1: VerdantTextFieldData2 = VerdantTextFieldData2 {
                value: String::from(self.field_0.as_str()),
                forward: arg_0,
            };
            p::begin_delivery(cx);
            cx.emit(VerdantTextFieldSignal::advanced(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_27(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut pending_5 = p::PendingWrite::new(&self.field_5);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            let mut effect_1: Option<(VerdantTextFieldData1,)> = None;
            pending_5.write(false);
            pending_1.write(false);
            if self.props.commitOnBlur {
                effect_1 = Some((VerdantTextFieldData1 {
                    value: String::from(self.field_0.as_str()),
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_5.finish() {
                changed |= self.field_5 != next;
                self.field_5 = next;
            }
            if let Some(next) = pending_1.finish() {
                changed |= self.field_1 != next;
                self.field_1 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantTextFieldSignal::blurred(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_28(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: String,
            arg_1: bool,
            arg_2: bool,
        ) -> ActionOutcome {
            let local_1: VerdantTextFieldData3 = VerdantTextFieldData3 {
                key: arg_0,
                value: String::from(self.field_0.as_str()),
                shift: arg_1,
                command: arg_2,
            };
            p::begin_delivery(cx);
            cx.emit(VerdantTextFieldSignal::navigated(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_fn_7(f0: &str) -> bool {
            f0 == ""
        }

        fn __pui_fn_8(f2: f64, f3: f64) -> bool {
            f2 != f3
        }
    }

    impl g::Render for VerdantTextField {
        fn render(&mut self, _window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let text_1 = Str::from(self.field_0.as_str());
            let mut node = g::div();
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.child(g::Text::new(
                ("VerdantTextField/1", cx.entity_id()).into(),
                text_1,
            ));
            node
        }
    }
}

pub use self::__pui_generated::*;
