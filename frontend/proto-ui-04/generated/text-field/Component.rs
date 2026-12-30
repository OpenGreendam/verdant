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

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData1 {
        pub value: String,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData2 {
        pub forward: bool,
        pub value: String,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData3 {
        pub up: bool,
        pub value: String,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData4 {
        pub command: bool,
        pub key: String,
        pub shift: bool,
        pub value: String,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData5 {}

    #[derive(Clone, Debug, PartialEq)]
    pub enum VerdantTextFieldData6 {
        Case0(VerdantTextFieldData5),
        Case1(VerdantTextFieldData1),
    }

    impl VerdantTextFieldData6 {
        pub fn kind(&self) -> &'static str {
            match self {
                Self::Case0(_) => "none",
                Self::Case1(_) => "some",
            }
        }

        pub fn none() -> Self {
            Self::Case0(VerdantTextFieldData5 {})
        }

        pub fn as_none(&self) -> Option<&VerdantTextFieldData5> {
            match self {
                Self::Case0(p) => Some(p),
                _ => None,
            }
        }

        pub fn some(a0: String) -> Self {
            Self::Case1(VerdantTextFieldData1 { value: a0 })
        }

        pub fn as_some(&self) -> Option<&VerdantTextFieldData1> {
            match self {
                Self::Case1(p) => Some(p),
                _ => None,
            }
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData7 {
        pub direction: String,
        pub end: f64,
        pub start: f64,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData8 {
        pub value: VerdantTextFieldData7,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum VerdantTextFieldData9 {
        Case0(VerdantTextFieldData5),
        Case1(VerdantTextFieldData8),
    }

    impl VerdantTextFieldData9 {
        pub fn kind(&self) -> &'static str {
            match self {
                Self::Case0(_) => "none",
                Self::Case1(_) => "some",
            }
        }

        pub fn none() -> Self {
            Self::Case0(VerdantTextFieldData5 {})
        }

        pub fn as_none(&self) -> Option<&VerdantTextFieldData5> {
            match self {
                Self::Case0(p) => Some(p),
                _ => None,
            }
        }

        pub fn some(a0: VerdantTextFieldData7) -> Self {
            Self::Case1(VerdantTextFieldData8 { value: a0 })
        }

        pub fn as_some(&self) -> Option<&VerdantTextFieldData8> {
            match self {
                Self::Case1(p) => Some(p),
                _ => None,
            }
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData10 {
        pub composing: bool,
        pub data: VerdantTextFieldData6,
        pub inputType: VerdantTextFieldData6,
        pub selection: VerdantTextFieldData9,
        pub r#type: String,
        pub value: String,
    }

    pub type VerdantTextFieldData11 = Option<String>;

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantTextFieldData12 {
        pub altKey: bool,
        pub code: String,
        pub ctrlKey: bool,
        pub key: String,
        pub metaKey: bool,
        pub repeat: bool,
        pub shiftKey: bool,
    }

    #[derive(Clone, Debug)]
    pub struct VerdantTextFieldProps {
        pub label: String,
        pub initialValue: String,
        pub plain: bool,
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
                plain: false,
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
        value: String,
        composing: bool,
        focused: bool,
    }

    impl VerdantTextFieldProjection {
        pub fn value(&self) -> &str {
            self.value.as_str()
        }

        pub fn composing(&self) -> bool {
            self.composing
        }

        pub fn focused(&self) -> bool {
            self.focused
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantTextFieldSignal {
        changed(VerdantTextFieldData0),
        compositionEnded(VerdantTextFieldData1),
        submitted(VerdantTextFieldData1),
        canceled(VerdantTextFieldData1),
        advanced(VerdantTextFieldData2),
        entered(VerdantTextFieldData1),
        blurred(VerdantTextFieldData1),
        stepped(VerdantTextFieldData3),
        navigated(VerdantTextFieldData4),
    }

    impl g::EventEmitter<VerdantTextFieldSignal> for VerdantTextField {}

    pub struct VerdantTextField {
        props: VerdantTextFieldProps,
        style_projection: Option<Box<dyn Fn(&VerdantTextFieldProjection, &mut Sty)>>,
        field_0: bool,
        field_1: bool,
        field_2: String,
        field_3: bool,
        field_4: bool,
        field_5: bool,
        field_6: bool,
        observer_value_0: bool,
        publication: p::PublicationQueue<VerdantTextFieldCommand>,
        focus_handle: g::FocusHandle,
        focus_events: p::FocusEvents,
        text_control: p::text_control::ProtoTextControl,
        resolve_token: Box<dyn Fn(&str, &mut Sty)>,
    }

    pub struct VerdantTextFieldActions<'a, 'app> {
        owner: &'a mut VerdantTextField,
        cx: &'a mut Cx<'app, VerdantTextField>,
    }

    impl VerdantTextFieldActions<'_, '_> {
        pub fn replace(&mut self, arg_0: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantTextFieldCommand::Action12(arg_0), __pui_c)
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
                    __pui_v.__pui_submit(VerdantTextFieldCommand::Action13, __pui_c)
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
                    __pui_v.__pui_submit(VerdantTextFieldCommand::Action14, __pui_c)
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
                    __pui_v.__pui_submit(VerdantTextFieldCommand::Action15(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn focusSelf(&mut self, window: &mut g::Window) {
            let view = &*self.owner;
            let cx = &mut *self.cx;
            window.focus(&view.focus_handle, cx);
        }

        pub fn select(&mut self, anchor: f64, focus: f64) -> bool {
            let (accepted, facts) = self
                .owner
                .text_control
                .set_selection(anchor, focus, self.cx);
            if let Some(facts) = facts {
                self.owner.__pui_text_edit(self.cx, facts);
            }
            self.cx.notify();
            accepted
        }
    }

    enum VerdantTextFieldCommand {
        Props(VerdantTextFieldProps),
        Action12(String),
        Action13,
        Action14,
        Action15(bool),
        Action18(VerdantTextFieldData12),
        Action28(bool, bool),
        Action8(VerdantTextFieldData10),
        Action16,
    }

    impl VerdantTextField {
        pub fn new(
            props: VerdantTextFieldProps,
            resolve_token: impl Fn(&str, &mut Sty) + 'static,
            cx: &mut Cx<Self>,
        ) -> Self {
            let field_0 = false;
            let field_1 = false;
            let field_2 = String::from(props.initialValue.as_str());
            let field_3 = false;
            let field_4 = props.advanceOnTab;
            let field_5 = props.searchNavigation;
            let field_6 = props.searchNavigation || props.hasNumeric;
            let observer_value_0 = field_0;
            let text_control = p::text_control::ProtoTextControl::new(
                p::text_control::ProtoTextConfig {
                    multiline: false,
                    value: Self::__pui_fn_9(field_2.as_str()),
                    default_value: String::new(),
                    disabled: false,
                    read_only: false,
                    placeholder: String::from(props.label.as_str()),
                    required: false,
                    min_length: None,
                    max_length: None,
                    labelled_by: String::new(),
                    described_by: String::new(),
                    hints: p::text_control::TextInputHints {
                        name: String::new(),
                        auto_complete: String::new(),
                        input_mode: String::new(),
                        wrap: String::new(),
                        cols: None,
                    },
                    enter_key_hint: String::new(),
                    rows: None,
                },
                cx.weak_entity(),
                Some(Self::__pui_text_edit),
                cx,
            );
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
                observer_value_0,
                publication: p::PublicationQueue::new(),
                focus_handle: cx.focus_handle().tab_stop(true),
                focus_events: p::FocusEvents::default(),
                text_control,
                resolve_token: Box::new(resolve_token),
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
                value: String::from(self.field_2.as_str()),
                composing: self.field_3,
                focused: self.field_0,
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
                    let changed =
                        self.props.label != props.label || self.props.plain != props.plain;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        self.__pui_sync_text_control(cx);
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantTextFieldCommand::Action12(arg_0) => self.__pui_action_12(cx, arg_0),
                VerdantTextFieldCommand::Action13 => self.__pui_action_13(cx),
                VerdantTextFieldCommand::Action14 => self.__pui_action_14(cx),
                VerdantTextFieldCommand::Action15(arg_0) => self.__pui_action_15(cx, arg_0),
                VerdantTextFieldCommand::Action18(arg_0) => self.__pui_action_18(cx, arg_0),
                VerdantTextFieldCommand::Action28(arg_0, arg_1) => {
                    self.__pui_action_28(cx, arg_0, arg_1)
                }
                VerdantTextFieldCommand::Action8(arg_0) => self.__pui_action_8(cx, arg_0),
                VerdantTextFieldCommand::Action16 => self.__pui_action_16(cx),
            }
        }

        fn __pui_action_12(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            pending_2.write(arg_0);
            let mut changed = false;
            if let Some(next) = pending_2.finish() {
                changed |= self.field_2 != next;
                self.field_2 = next;
            }
            if changed {
                p::begin_delivery(cx);
                self.__pui_sync_text_control(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_13(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let local_1: VerdantTextFieldData1 = VerdantTextFieldData1 {
                value: String::from(self.field_2.as_str()),
            };
            p::begin_delivery(cx);
            cx.emit(VerdantTextFieldSignal::submitted(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_14(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let local_1: VerdantTextFieldData1 = VerdantTextFieldData1 {
                value: String::from(self.field_2.as_str()),
            };
            p::begin_delivery(cx);
            cx.emit(VerdantTextFieldSignal::canceled(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_15(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let local_1: VerdantTextFieldData2 = VerdantTextFieldData2 {
                value: String::from(self.field_2.as_str()),
                forward: arg_0,
            };
            p::begin_delivery(cx);
            cx.emit(VerdantTextFieldSignal::advanced(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_18(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: VerdantTextFieldData12,
        ) -> ActionOutcome {
            let mut effect_1: Option<(VerdantTextFieldData3,)> = None;
            let mut effect_2: Option<(VerdantTextFieldData4,)> = None;
            let mut effect_3: Option<(VerdantTextFieldData1,)> = None;
            let mut effect_4: Option<(VerdantTextFieldData1,)> = None;
            let mut effect_5: Option<(VerdantTextFieldData2,)> = None;
            if self.field_3 {
                return ActionOutcome::Committed;
            }
            let local_6: bool = arg_0.ctrlKey || arg_0.metaKey;
            let local_7: bool = self.props.searchNavigation;
            let __pui_cse_0 = arg_0.key.as_str();
            let local_8: bool = __pui_cse_0 == "ArrowUp" || __pui_cse_0 == "ArrowDown";
            let local_9: bool = local_6
                && !arg_0.shiftKey
                && (arg_0.key.as_str() == "f" || arg_0.key.as_str() == "F");
            if local_8 && self.props.hasNumeric {
                effect_1 = Some((VerdantTextFieldData3 {
                    value: String::from(self.field_2.as_str()),
                    up: arg_0.key.as_str() == "ArrowUp",
                },));
                p::begin_delivery(cx);
                if let Some(prepared_10) = effect_1.take() {
                    cx.emit(VerdantTextFieldSignal::stepped(prepared_10.0));
                }
                self.publication.mark(cx, true, Self::__pui_resume);
                return ActionOutcome::Committed;
            }
            if local_7
                && (local_8
                    || local_9
                    || arg_0.key.as_str() == "Enter"
                    || arg_0.key.as_str() == "Escape")
            {
                effect_2 = Some((VerdantTextFieldData4 {
                    key: if local_9 {
                        String::from("f")
                    } else {
                        String::from(arg_0.key.as_str())
                    },
                    value: String::from(self.field_2.as_str()),
                    shift: arg_0.shiftKey,
                    command: local_6,
                },));
            }
            if __pui_cse_0 == "Enter" && self.props.submitOnEnter {
                effect_3 = Some((VerdantTextFieldData1 {
                    value: String::from(self.field_2.as_str()),
                },));
            }
            if __pui_cse_0 == "Escape" && self.props.cancelOnEscape {
                effect_4 = Some((VerdantTextFieldData1 {
                    value: String::from(self.field_2.as_str()),
                },));
            }
            if __pui_cse_0 == "Tab" && self.props.advanceOnTab {
                effect_5 = Some((VerdantTextFieldData2 {
                    value: String::from(self.field_2.as_str()),
                    forward: !arg_0.shiftKey,
                },));
            }
            p::begin_delivery(cx);
            if let Some(prepared_11) = effect_2.take() {
                cx.emit(VerdantTextFieldSignal::navigated(prepared_11.0));
            }
            if let Some(prepared_12) = effect_3.take() {
                cx.emit(VerdantTextFieldSignal::submitted(prepared_12.0));
            }
            if let Some(prepared_13) = effect_4.take() {
                cx.emit(VerdantTextFieldSignal::canceled(prepared_13.0));
            }
            if let Some(prepared_14) = effect_5.take() {
                cx.emit(VerdantTextFieldSignal::advanced(prepared_14.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_28(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: bool,
            arg_1: bool,
        ) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            pending_0.write(arg_0);
            pending_1.write(arg_1);
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
            }
            if let Some(next) = pending_1.finish() {
                self.field_1 = next;
            }
            let observer_changed_0 = {
                let next = self.field_0;
                let changed = self.observer_value_0 != next;
                self.observer_value_0 = next;
                changed
            };
            if changed || observer_changed_0 {
                p::begin_delivery(cx);
                if observer_changed_0 {
                    self.publication
                        .q
                        .push_back(VerdantTextFieldCommand::Action16);
                }
                if changed {
                    self.__pui_sync_text_control(cx);
                    cx.notify();
                }
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_8(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: VerdantTextFieldData10,
        ) -> ActionOutcome {
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut effect_1: Option<(VerdantTextFieldData1,)> = None;
            let mut effect_2: Option<(VerdantTextFieldData0,)> = None;
            let local_3: bool = *pending_3.read() && !arg_0.composing;
            pending_2.write(String::from(arg_0.value.as_str()));
            pending_3.write(arg_0.composing);
            if local_3 {
                effect_1 = Some((VerdantTextFieldData1 {
                    value: String::from(arg_0.value.as_str()),
                },));
            }
            if arg_0.r#type.as_str() == "input" {
                effect_2 = Some((VerdantTextFieldData0 {
                    value: String::from(arg_0.value.as_str()),
                    composing: arg_0.composing,
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_2.finish() {
                changed |= self.field_2 != next;
                self.field_2 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            p::begin_delivery(cx);
            if changed {
                self.__pui_sync_text_control(cx);
                cx.notify();
            }
            if let Some(prepared_4) = effect_1.take() {
                cx.emit(VerdantTextFieldSignal::compositionEnded(prepared_4.0));
            }
            if let Some(prepared_5) = effect_2.take() {
                cx.emit(VerdantTextFieldSignal::changed(prepared_5.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_16(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            let mut effect_1: Option<(VerdantTextFieldData1,)> = None;
            let mut effect_2: Option<(VerdantTextFieldData1,)> = None;
            if self.field_0 {
                effect_1 = Some((VerdantTextFieldData1 {
                    value: String::from(self.field_2.as_str()),
                },));
                p::begin_delivery(cx);
                if let Some(prepared_3) = effect_1.take() {
                    cx.emit(VerdantTextFieldSignal::entered(prepared_3.0));
                }
                self.publication.mark(cx, true, Self::__pui_resume);
                return ActionOutcome::Committed;
            }
            pending_3.write(false);
            if self.props.commitOnBlur {
                effect_2 = Some((VerdantTextFieldData1 {
                    value: String::from(self.field_2.as_str()),
                },));
            }
            let mut changed = false;
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            p::begin_delivery(cx);
            if changed {
                self.__pui_sync_text_control(cx);
                cx.notify();
            }
            if let Some(prepared_4) = effect_2.take() {
                cx.emit(VerdantTextFieldSignal::blurred(prepared_4.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_sync_text_control(&self, cx: &mut Cx<Self>) {
            self.text_control.sync(
                p::text_control::ProtoTextConfig {
                    multiline: false,
                    value: Self::__pui_fn_9(self.field_2.as_str()),
                    default_value: String::new(),
                    disabled: false,
                    read_only: false,
                    placeholder: String::from(self.props.label.as_str()),
                    required: false,
                    min_length: None,
                    max_length: None,
                    labelled_by: String::new(),
                    described_by: String::new(),
                    hints: p::text_control::TextInputHints {
                        name: String::new(),
                        auto_complete: String::new(),
                        input_mode: String::new(),
                        wrap: String::new(),
                        cols: None,
                    },
                    enter_key_hint: String::new(),
                    rows: None,
                },
                cx,
            );
        }

        fn __pui_text_events(
            &mut self,
            events: Vec<p::text_control::ProtoTextEditFacts>,
            cx: &mut Cx<Self>,
        ) {
            if !events.is_empty() {
                let snapshot = self.text_control.begin_edit_callback();
                for facts in events {
                    self.__pui_text_edit(cx, facts);
                }
                self.text_control.end_edit_callback(snapshot);
                self.text_control.schedule_controlled_restore(cx);
                cx.notify();
            }
        }

        fn __pui_text_blur(&mut self, cx: &mut Cx<Self>) {
            let events = self.text_control.handle_blur(cx);
            self.__pui_text_events(events, cx);
        }

        fn __pui_text_edit(
            &mut self,
            cx: &mut Cx<Self>,
            facts: p::text_control::ProtoTextEditFacts,
        ) {
            let facts = VerdantTextFieldData10 {
                composing: facts.composing,
                data: match facts.data {
                    Some(v) => VerdantTextFieldData6::Case1(VerdantTextFieldData1 { value: v }),
                    None => VerdantTextFieldData6::Case0(VerdantTextFieldData5 {}),
                },
                inputType: match facts.input_type {
                    Some(v) => VerdantTextFieldData6::Case1(VerdantTextFieldData1 { value: v }),
                    None => VerdantTextFieldData6::Case0(VerdantTextFieldData5 {}),
                },
                selection: match facts.selection {
                    Some(v) => VerdantTextFieldData9::Case1(VerdantTextFieldData8 {
                        value: VerdantTextFieldData7 {
                            direction: String::from(v.direction),
                            end: v.end,
                            start: v.start,
                        },
                    }),
                    None => VerdantTextFieldData9::Case0(VerdantTextFieldData5 {}),
                },
                r#type: String::from(facts.kind),
                value: facts.value,
            };
            p::dispatch_action(
                true,
                self,
                cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantTextFieldCommand::Action8(facts), __pui_c)
                },
                |_, _| {},
            );
        }

        fn __pui_focus_changed(&mut self, focused: bool, visible: bool, cx: &mut Cx<Self>) {
            p::dispatch_action(
                true,
                self,
                cx,
                move |__pui_v, __pui_c| {
                    __pui_v
                        .__pui_submit(VerdantTextFieldCommand::Action28(focused, visible), __pui_c)
                },
                |_, _| {},
            );
        }

        fn __pui_fn_9(f2: &str) -> VerdantTextFieldData11 {
            Some(String::from(f2))
        }
    }

    impl g::Render for VerdantTextField {
        fn render(&mut self, window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            self.__pui_sync_text_control(cx);
            self.text_control
                .watch_blur(&self.focus_handle, window, cx, Self::__pui_text_blur);
            self.focus_events
                .watch(&self.focus_handle, window, cx, Self::__pui_focus_changed);
            let mut node = g::div()
                .id(("VerdantTextField", cx.entity_id()))
                .role(g::Role::TextInput);
            node = node.aria_label(Str::from(self.props.label.as_str()));
            p::style_rules(
                &[
                    (
                        self.props.plain,
                        &[
                            "flex",
                            "items-center",
                            "size-full",
                            "text-foreground",
                            "text-body",
                        ],
                    ),
                    (
                        !self.props.plain,
                        &[
                            "flex",
                            "items-center",
                            "w-full",
                            "h-control",
                            "px-field",
                            "bg-field",
                            "text-foreground",
                            "rounded-control",
                            "text-body",
                        ],
                    ),
                ],
                Some(self.resolve_token.as_ref()),
                node.style(),
            );
            if !self.props.plain && self.field_0 {
                (self.resolve_token)("ring-field", node.style());
            }
            node = node.track_focus(&self.focus_handle);
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.on_key_down(cx.listener(|view, ev: &g::KeyDownEvent, window, cx| {
                let input_0 = VerdantTextFieldData12 {
                    altKey: ev.keystroke.modifiers.alt,
                    code: String::new(),
                    ctrlKey: ev.keystroke.modifiers.control,
                    key: p::portable_key(&ev.keystroke),
                    metaKey: ev.keystroke.modifiers.platform,
                    repeat: ev.is_held,
                    shiftKey: ev.keystroke.modifiers.shift,
                };
                if !view.field_3
                    && ((&input_0).key.as_str() == "Enter"
                        || (&input_0).key.as_str() == "Escape"
                        || (&input_0).key.as_str() == "Tab" && view.field_4
                        || ((&input_0).key.as_str() == "ArrowUp"
                            || (&input_0).key.as_str() == "ArrowDown")
                            && view.field_6
                        || view.field_5
                            && ((&input_0).ctrlKey || (&input_0).metaKey)
                            && !(&input_0).shiftKey
                            && ((&input_0).key.as_str() == "f" || (&input_0).key.as_str() == "F"))
                {
                    window.prevent_default();
                }
                p::dispatch_action(
                    true,
                    view,
                    cx,
                    move |__pui_v, __pui_c| {
                        __pui_v.__pui_submit(VerdantTextFieldCommand::Action18(input_0), __pui_c)
                    },
                    |_, _| {},
                );
            }));
            node = node.on_mouse_down(
                g::MouseButton::Left,
                cx.listener(|view, ev: &g::MouseDownEvent, window, cx| {
                    let events =
                        view.text_control
                            .handle_mouse_down(ev, &view.focus_handle, window, cx);
                    view.__pui_text_events(events, cx);
                }),
            );
            node = node.on_key_down(cx.listener(|view, ev: &g::KeyDownEvent, window, cx| {
                let events = view.text_control.handle_key_down(ev, window, cx);
                view.__pui_text_events(events, cx);
            }));
            node = p::text_control::text_control_selection(node, &self.text_control);
            node = node.child(self.text_control.element(&self.focus_handle));
            p::text_control::text_control_a11y(node, &self.text_control, window, cx)
        }
    }
}

pub use self::__pui_generated::*;
