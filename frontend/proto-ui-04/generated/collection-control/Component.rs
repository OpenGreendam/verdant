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
    pub struct VerdantCollectionControlData0 {
        pub extend: bool,
        pub index: f64,
    }

    fn __pui_changed_0(
        l: &VerdantCollectionControlData0,
        r: &VerdantCollectionControlData0,
    ) -> bool {
        l.extend != r.extend || p::diff_f64(l.index, r.index)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantCollectionControlData1 {
        pub index: f64,
        pub selected: bool,
    }

    fn __pui_changed_1(
        l: &VerdantCollectionControlData1,
        r: &VerdantCollectionControlData1,
    ) -> bool {
        p::diff_f64(l.index, r.index) || l.selected != r.selected
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantCollectionControlData2 {
        pub cursor: f64,
        pub hasIndex: bool,
        pub index: f64,
    }

    fn __pui_changed_2(
        l: &VerdantCollectionControlData2,
        r: &VerdantCollectionControlData2,
    ) -> bool {
        p::diff_f64(l.cursor, r.cursor) || l.hasIndex != r.hasIndex || p::diff_f64(l.index, r.index)
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantCollectionControlData3 {
        pub index: f64,
        pub keyboard: bool,
    }

    fn __pui_changed_3(
        l: &VerdantCollectionControlData3,
        r: &VerdantCollectionControlData3,
    ) -> bool {
        p::diff_f64(l.index, r.index) || l.keyboard != r.keyboard
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantCollectionControlData4 {
        pub command: bool,
        pub key: String,
        pub shift: bool,
    }

    fn __pui_changed_4(
        l: &VerdantCollectionControlData4,
        r: &VerdantCollectionControlData4,
    ) -> bool {
        l.command != r.command || l.key != r.key || l.shift != r.shift
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantCollectionControlData5 {
        pub authority: String,
    }

    fn __pui_changed_5(
        l: &VerdantCollectionControlData5,
        r: &VerdantCollectionControlData5,
    ) -> bool {
        l.authority != r.authority
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantCollectionControlData6 {
        pub index: f64,
    }

    fn __pui_changed_6(
        l: &VerdantCollectionControlData6,
        r: &VerdantCollectionControlData6,
    ) -> bool {
        p::diff_f64(l.index, r.index)
    }

    #[derive(Clone, Debug)]
    pub struct VerdantCollectionControlProps {
        pub mode: String,
        pub orientation: String,
        pub label: String,
        pub propCursor: f64,
        pub count: f64,
        pub disabled: bool,
        pub hasExpanded: bool,
        pub expandedIndex: f64,
        pub authority: String,
    }

    impl VerdantCollectionControlProps {
        pub fn new() -> Self {
            Self {
                mode: String::from("listbox"),
                orientation: String::from("vertical"),
                label: String::from(""),
                propCursor: 0.0,
                count: 0.0,
                disabled: false,
                hasExpanded: false,
                expandedIndex: 0.0,
                authority: String::from(""),
            }
        }
    }

    impl Default for VerdantCollectionControlProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantCollectionControlProjection {
        mode: String,
        orientation: String,
        label: String,
        count: f64,
        disabled: bool,
        cursor: f64,
        focused: bool,
        hasExpanded: bool,
        expandedIndex: f64,
        lastRevealed: f64,
        authority: String,
        isMenu: bool,
        isTable: bool,
        isHorizontal: bool,
        isEmpty: bool,
    }

    impl VerdantCollectionControlProjection {
        pub fn mode(&self) -> &str {
            self.mode.as_str()
        }

        pub fn orientation(&self) -> &str {
            self.orientation.as_str()
        }

        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn count(&self) -> f64 {
            self.count
        }

        pub fn disabled(&self) -> bool {
            self.disabled
        }

        pub fn cursor(&self) -> f64 {
            self.cursor
        }

        pub fn focused(&self) -> bool {
            self.focused
        }

        pub fn hasExpanded(&self) -> bool {
            self.hasExpanded
        }

        pub fn expandedIndex(&self) -> f64 {
            self.expandedIndex
        }

        pub fn lastRevealed(&self) -> f64 {
            self.lastRevealed
        }

        pub fn authority(&self) -> &str {
            self.authority.as_str()
        }

        pub fn isMenu(&self) -> bool {
            self.isMenu
        }

        pub fn isTable(&self) -> bool {
            self.isTable
        }

        pub fn isHorizontal(&self) -> bool {
            self.isHorizontal
        }

        pub fn isEmpty(&self) -> bool {
            self.isEmpty
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantCollectionControlSignal {
        selected(VerdantCollectionControlData0),
        activated(VerdantCollectionControlData0),
        selectionChanged(VerdantCollectionControlData1),
        expanded(VerdantCollectionControlData2),
        contextRequested(VerdantCollectionControlData3),
        commandRequested(VerdantCollectionControlData4),
        closed(VerdantCollectionControlData5),
        revealed(VerdantCollectionControlData6),
    }

    impl g::EventEmitter<VerdantCollectionControlSignal> for VerdantCollectionControl {}

    pub struct VerdantCollectionControl {
        props: VerdantCollectionControlProps,
        style_projection: Option<Box<dyn Fn(&VerdantCollectionControlProjection, &mut Sty)>>,
        field_0: f64,
        field_1: bool,
        field_2: f64,
        publication: p::PublicationQueue<VerdantCollectionControlCommand>,
    }

    pub struct VerdantCollectionControlActions<'a, 'app> {
        owner: &'a mut VerdantCollectionControl,
        cx: &'a mut Cx<'app, VerdantCollectionControl>,
    }

    impl VerdantCollectionControlActions<'_, '_> {
        pub fn syncCursor(&mut self, arg_0: f64) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantCollectionControlCommand::Action18(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn reconcile(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantCollectionControlCommand::Action19, __pui_c)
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
                    __pui_v.__pui_submit(VerdantCollectionControlCommand::Action20(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn select(
            &mut self,
            arg_0: f64,
            arg_1: bool,
            arg_2: String,
            arg_3: bool,
        ) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantCollectionControlCommand::Action21(arg_0, arg_1, arg_2, arg_3),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn choose(&mut self, arg_0: f64, arg_1: bool, arg_2: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantCollectionControlCommand::Action22(arg_0, arg_1, arg_2),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn activate(&mut self, arg_0: f64, arg_1: bool, arg_2: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantCollectionControlCommand::Action23(arg_0, arg_1, arg_2),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn chooseSelection(&mut self, arg_0: f64, arg_1: bool, arg_2: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantCollectionControlCommand::Action24(arg_0, arg_1, arg_2),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn expand(&mut self, arg_0: bool, arg_1: f64, arg_2: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantCollectionControlCommand::Action25(arg_0, arg_1, arg_2),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn dismiss(&mut self, arg_0: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantCollectionControlCommand::Action26(arg_0), __pui_c)
                },
                |_, _| {},
            )
        }

        pub fn contextAt(&mut self, arg_0: f64, arg_1: bool, arg_2: String) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantCollectionControlCommand::Action27(arg_0, arg_1, arg_2),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }

        pub fn command(
            &mut self,
            arg_0: String,
            arg_1: bool,
            arg_2: bool,
            arg_3: String,
        ) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(
                        VerdantCollectionControlCommand::Action28(arg_0, arg_1, arg_2, arg_3),
                        __pui_c,
                    )
                },
                |_, _| {},
            )
        }
    }

    enum VerdantCollectionControlCommand {
        Props(VerdantCollectionControlProps),
        Action18(f64),
        Action19,
        Action20(bool),
        Action21(f64, bool, String, bool),
        Action22(f64, bool, String),
        Action23(f64, bool, String),
        Action24(f64, bool, String),
        Action25(bool, f64, String),
        Action26(String),
        Action27(f64, bool, String),
        Action28(String, bool, bool, String),
    }

    impl VerdantCollectionControl {
        pub fn new(props: VerdantCollectionControlProps) -> Self {
            let field_0 = props.propCursor;
            let field_1 = false;
            let field_2 = -1.0;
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
            s: impl Fn(&VerdantCollectionControlProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantCollectionControlProjection {
            VerdantCollectionControlProjection {
                mode: String::from(self.props.mode.as_str()),
                orientation: String::from(self.props.orientation.as_str()),
                label: String::from(self.props.label.as_str()),
                count: self.props.count,
                disabled: self.props.disabled,
                cursor: self.field_0,
                focused: self.field_1,
                hasExpanded: self.props.hasExpanded,
                expandedIndex: self.props.expandedIndex,
                lastRevealed: self.field_2,
                authority: String::from(self.props.authority.as_str()),
                isMenu: Self::__pui_fn_3(self.props.mode.as_str()),
                isTable: Self::__pui_fn_4(self.props.mode.as_str()),
                isHorizontal: Self::__pui_fn_5(self.props.orientation.as_str()),
                isEmpty: Self::__pui_fn_6(self.props.count),
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantCollectionControlProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantCollectionControlCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantCollectionControlActions<'a, 'app> {
            VerdantCollectionControlActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantCollectionControlCommand,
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
            cmd: VerdantCollectionControlCommand,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            match cmd {
                VerdantCollectionControlCommand::Props(props) => {
                    let changed = self.props.mode != props.mode
                        || self.props.orientation != props.orientation
                        || self.props.label != props.label
                        || p::diff_f64(self.props.count, props.count)
                        || self.props.disabled != props.disabled
                        || self.props.hasExpanded != props.hasExpanded
                        || p::diff_f64(self.props.expandedIndex, props.expandedIndex)
                        || self.props.authority != props.authority;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantCollectionControlCommand::Action18(arg_0) => self.__pui_action_18(cx, arg_0),
                VerdantCollectionControlCommand::Action19 => self.__pui_action_19(cx),
                VerdantCollectionControlCommand::Action20(arg_0) => self.__pui_action_20(cx, arg_0),
                VerdantCollectionControlCommand::Action21(arg_0, arg_1, arg_2, arg_3) => {
                    self.__pui_action_21(cx, arg_0, arg_1, arg_2, arg_3)
                }
                VerdantCollectionControlCommand::Action22(arg_0, arg_1, arg_2) => {
                    self.__pui_action_22(cx, arg_0, arg_1, arg_2)
                }
                VerdantCollectionControlCommand::Action23(arg_0, arg_1, arg_2) => {
                    self.__pui_action_23(cx, arg_0, arg_1, arg_2)
                }
                VerdantCollectionControlCommand::Action24(arg_0, arg_1, arg_2) => {
                    self.__pui_action_24(cx, arg_0, arg_1, arg_2)
                }
                VerdantCollectionControlCommand::Action25(arg_0, arg_1, arg_2) => {
                    self.__pui_action_25(cx, arg_0, arg_1, arg_2)
                }
                VerdantCollectionControlCommand::Action26(arg_0) => self.__pui_action_26(cx, arg_0),
                VerdantCollectionControlCommand::Action27(arg_0, arg_1, arg_2) => {
                    self.__pui_action_27(cx, arg_0, arg_1, arg_2)
                }
                VerdantCollectionControlCommand::Action28(arg_0, arg_1, arg_2, arg_3) => {
                    self.__pui_action_28(cx, arg_0, arg_1, arg_2, arg_3)
                }
            }
        }

        fn __pui_action_18(&mut self, cx: &mut Cx<Self>, arg_0: f64) -> ActionOutcome {
            let __prev_0 = self.field_0;
            self.field_0 = arg_0;
            if p::diff_f64(__prev_0, self.field_0) {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_19(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let __prev_0 = self.field_0;
            self.field_0 = self.props.propCursor;
            if p::diff_f64(__prev_0, self.field_0) {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_20(&mut self, cx: &mut Cx<Self>, arg_0: bool) -> ActionOutcome {
            let __prev_1 = self.field_1;
            self.field_1 = arg_0;
            if __prev_1 != self.field_1 {
                p::begin_delivery(cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_21(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: bool,
            arg_2: String,
            arg_3: bool,
        ) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut effect_1: Option<(VerdantCollectionControlData0,)> = None;
            let mut effect_2: Option<(VerdantCollectionControlData6,)> = None;
            if self.props.disabled || self.props.authority.as_str() != arg_2.as_str() {
                return ActionOutcome::Committed;
            }
            if self.props.count == 0.0 {
                return ActionOutcome::Committed;
            }
            pending_0.write(arg_0);
            effect_1 = Some((VerdantCollectionControlData0 {
                index: arg_0,
                extend: arg_1,
            },));
            if arg_3 {
                pending_2.write(arg_0);
                effect_2 = Some((VerdantCollectionControlData6 { index: arg_0 },));
            }
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= p::diff_f64(self.field_0, next);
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
                cx.emit(VerdantCollectionControlSignal::selected(prepared_3.0));
            }
            if let Some(prepared_4) = effect_2.take() {
                cx.emit(VerdantCollectionControlSignal::revealed(prepared_4.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_22(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: bool,
            arg_2: String,
        ) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut effect_1: Option<(VerdantCollectionControlData0,)> = None;
            let mut effect_2: Option<(VerdantCollectionControlData0,)> = None;
            if self.props.disabled || self.props.authority.as_str() != arg_2.as_str() {
                return ActionOutcome::Committed;
            }
            if self.props.count == 0.0 {
                return ActionOutcome::Committed;
            }
            pending_0.write(arg_0);
            effect_1 = Some((VerdantCollectionControlData0 {
                index: arg_0,
                extend: arg_1,
            },));
            effect_2 = Some((VerdantCollectionControlData0 {
                index: arg_0,
                extend: arg_1,
            },));
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= p::diff_f64(self.field_0, next);
                self.field_0 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_3) = effect_1.take() {
                cx.emit(VerdantCollectionControlSignal::selected(prepared_3.0));
            }
            if let Some(prepared_4) = effect_2.take() {
                cx.emit(VerdantCollectionControlSignal::activated(prepared_4.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_23(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: bool,
            arg_2: String,
        ) -> ActionOutcome {
            let mut effect_1: Option<(VerdantCollectionControlData0,)> = None;
            if self.props.disabled || self.props.authority.as_str() != arg_2.as_str() {
                return ActionOutcome::Committed;
            }
            if self.props.count == 0.0 {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantCollectionControlData0 {
                index: arg_0,
                extend: arg_1,
            },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantCollectionControlSignal::activated(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_24(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: bool,
            arg_2: String,
        ) -> ActionOutcome {
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut effect_1: Option<(VerdantCollectionControlData1,)> = None;
            if self.props.disabled || self.props.authority.as_str() != arg_2.as_str() {
                return ActionOutcome::Committed;
            }
            if self.props.count == 0.0 {
                return ActionOutcome::Committed;
            }
            pending_0.write(arg_0);
            effect_1 = Some((VerdantCollectionControlData1 {
                index: arg_0,
                selected: arg_1,
            },));
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= p::diff_f64(self.field_0, next);
                self.field_0 = next;
            }
            p::begin_delivery(cx);
            if changed {
                cx.notify();
            }
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantCollectionControlSignal::selectionChanged(
                    prepared_2.0,
                ));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_25(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: bool,
            arg_1: f64,
            arg_2: String,
        ) -> ActionOutcome {
            let mut effect_1: Option<(VerdantCollectionControlData2,)> = None;
            if self.props.disabled || self.props.authority.as_str() != arg_2.as_str() {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantCollectionControlData2 {
                hasIndex: arg_0,
                index: arg_1,
                cursor: self.field_0,
            },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantCollectionControlSignal::expanded(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_26(&mut self, cx: &mut Cx<Self>, arg_0: String) -> ActionOutcome {
            let mut effect_1: Option<(VerdantCollectionControlData5,)> = None;
            if self.props.disabled || self.props.authority.as_str() != arg_0.as_str() {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantCollectionControlData5 { authority: arg_0 },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantCollectionControlSignal::closed(prepared_2.0));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_27(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: f64,
            arg_1: bool,
            arg_2: String,
        ) -> ActionOutcome {
            let mut effect_1: Option<(VerdantCollectionControlData3,)> = None;
            if self.props.disabled || self.props.authority.as_str() != arg_2.as_str() {
                return ActionOutcome::Committed;
            }
            if self.props.count == 0.0 {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantCollectionControlData3 {
                index: arg_0,
                keyboard: arg_1,
            },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantCollectionControlSignal::contextRequested(
                    prepared_2.0,
                ));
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
            arg_3: String,
        ) -> ActionOutcome {
            let mut effect_1: Option<(VerdantCollectionControlData4,)> = None;
            if self.props.disabled || self.props.authority.as_str() != arg_3.as_str() {
                return ActionOutcome::Committed;
            }
            effect_1 = Some((VerdantCollectionControlData4 {
                key: arg_0,
                shift: arg_1,
                command: arg_2,
            },));
            p::begin_delivery(cx);
            if let Some(prepared_2) = effect_1.take() {
                cx.emit(VerdantCollectionControlSignal::commandRequested(
                    prepared_2.0,
                ));
            }
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_fn_3(p0: &str) -> bool {
            p0 == "menu"
        }

        fn __pui_fn_4(p0: &str) -> bool {
            p0 == "table"
        }

        fn __pui_fn_5(p1: &str) -> bool {
            p1 == "horizontal"
        }

        fn __pui_fn_6(p4: f64) -> bool {
            p4 == 0.0
        }
    }

    impl g::Render for VerdantCollectionControl {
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
                ("VerdantCollectionControl/1", cx.entity_id()).into(),
                text_1,
            ));
            node
        }
    }
}

pub use self::__pui_generated::*;
