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
    use ::proto_ui_gpui_support::{self as p, anatomy as an, context as pc, ActionOutcome};

    type Cx<'a, T> = g::Context<'a, T>;
    type Str = g::SharedString;
    type Sty = g::StyleRefinement;

    #[derive(Clone, Debug, PartialEq)]
    pub struct AdwCaptionData0 {
        pub x: f64,
        pub y: f64,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct AdwCaptionData1 {
        pub origin: String,
        pub x: f64,
        pub y: f64,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct AdwCaptionData2 {
        pub selected: bool,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct AdwCaptionData3 {
        pub altKey: bool,
        pub code: String,
        pub ctrlKey: bool,
        pub key: String,
        pub metaKey: bool,
        pub repeat: bool,
        pub shiftKey: bool,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct __PuiPart0_0 {}

    pub use pc::MissingContext;

    #[derive(Clone, Default, PartialEq)]
    pub struct ContextSlots {}

    pub type ContextScope = pc::Scope<ContextSlots>;

    impl pc::ClearSlots for ContextSlots {
        fn clear_slots(&mut self) {}
    }

    impl pc::BindShared for ContextSlots {
        fn bind_shared(&mut self, shared: &pc::Shared) {}
    }

    #[derive(Clone, Debug)]
    pub struct AdwCaptionProps {
        pub label: String,
        pub role: String,
        pub variant: String,
        pub size: String,
        pub selected: bool,
        pub disabled: bool,
        pub popupOpen: bool,
        pub tabStop: bool,
        pub menu: bool,
    }

    impl AdwCaptionProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
                role: String::from("button"),
                variant: String::from("bare"),
                size: String::from("bare"),
                selected: false,
                disabled: false,
                popupOpen: false,
                tabStop: true,
                menu: false,
            }
        }
    }

    impl Default for AdwCaptionProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct AdwCaptionProjection {
        held: bool,
        hovered: bool,
        focused: bool,
    }

    impl AdwCaptionProjection {
        pub fn held(&self) -> bool {
            self.held
        }

        pub fn hovered(&self) -> bool {
            self.hovered
        }

        pub fn focused(&self) -> bool {
            self.focused
        }
    }

    #[derive(Clone, Debug)]
    pub enum AdwCaptionSignal {
        menuAsked(AdwCaptionData0),
        activated(AdwCaptionData2),
    }

    impl g::EventEmitter<AdwCaptionSignal> for AdwCaption {}

    pub struct AdwCaption {
        props: AdwCaptionProps,
        style_projection: Option<Box<dyn Fn(&AdwCaptionProjection, &mut Sty)>>,
        content: Option<Box<dyn Fn(&mut g::Window, &mut g::App) -> g::AnyElement>>,
        field_0: bool,
        field_1: bool,
        field_2: bool,
        field_3: bool,
        observer_value_0: bool,
        publication: p::PublicationQueue<AdwCaptionCommand>,
        view_epoch: p::view_epoch::ViewEpoch,
        ending: bool,
        cleanup_pending: usize,
        cleanup_owner: Option<g::Entity<Self>>,
        focus_handle: g::FocusHandle,
        focus_events: p::FocusEvents,
        scope: ContextScope,
        retired: bool,
        tree: an::Tree,
        parts_0_0: g::Entity<an::Parts<__PuiPart0_0>>,
    }

    pub struct AdwCaptionActions<'a, 'app> {
        owner: &'a mut AdwCaption,
        cx: &'a mut Cx<'app, AdwCaption>,
    }

    impl AdwCaptionActions<'_, '_> {
        pub fn focusSelf(&mut self, window: &mut g::Window) {
            let view = &*self.owner;
            if view.props.disabled {
                return;
            }
            let cx = &mut *self.cx;
            window.focus(&view.focus_handle, cx);
        }
    }

    enum AdwCaptionCommand {
        Sync(Option<ContextScope>, Option<AdwCaptionProps>),
        Unmounted10,
        Action16,
        Action10,
        Action17,
        Action18,
        Action11,
        Action19,
        Value2(AdwCaptionData1, p::ValueReply<bool>),
        Action87(bool, bool),
    }

    impl AdwCaption {
        fn __pui_observe_release(cx: &Cx<Self>) {
            let sub = cx.on_release(|o: &mut Self, a| o.__pui_release(a));
            sub.detach();
        }

        fn __pui_release(&mut self, app: &mut g::App) {
            if ::core::mem::replace(&mut self.retired, true) {
                return;
            }
            self.publication.retire(app);
            self.scope.withdraw(app);
            p::replace_opt(app, &mut self.style_projection, None);
            p::replace_opt(app, &mut self.content, None);
        }

        fn __pui_queue_unmounted(&mut self, cx: &mut Cx<Self>) {
            self.cleanup_pending -= 1;
            self.publication.q.push_back(AdwCaptionCommand::Unmounted10);
            if !self.publication.publishing {
                self.__pui_resume(cx);
            }
        }

        fn __pui_unmounted(&mut self, cx: &mut Cx<Self>) {
            if self.retired || self.ending {
                return;
            }
            self.cleanup_owner = Some(cx.entity());
            self.cleanup_pending += 1;
            p::dispatch_action(
                true,
                self,
                cx,
                |owner, cx| {
                    owner.__pui_queue_unmounted(cx);
                    ActionOutcome::Committed
                },
                |_, _| {},
            );
        }

        fn __pui_finish_cleanup(&mut self, cx: &mut Cx<Self>) {
            if self.cleanup_pending != 0 {
                return;
            }
            if self.ending {
                self.__pui_release(cx);
            }
            p::replace_opt(cx, &mut self.cleanup_owner, None);
        }

        pub fn mount(
            props: AdwCaptionProps,
            scope: &ContextScope,
            app: &mut g::App,
        ) -> Result<g::Entity<Self>, MissingContext> {
            if scope.resolve_token.is_none() {
                return Err(MissingContext {
                    key: MissingContext::GPUI_STYLE_RESOLVER,
                    file: "proto-ui-04/src/adw-pressable.ts",
                    start: 3908,
                    end: 3985,
                });
            }
            Ok(Self::__pui_mount(props, scope, app))
        }

        fn __pui_mount(
            props: AdwCaptionProps,
            scope: &ContextScope,
            app: &mut g::App,
        ) -> g::Entity<Self> {
            use g::AppContext as _;
            app.new(|cx| {
                let field_0 = false;
                let field_1 = false;
                let field_2 = false;
                let field_3 = false;
                let observer_value_0 = props.disabled;
                let tree = an::Tree::default();
                let parts_0_0 = cx.new(|_| an::Parts::new(&tree));
                Self::__pui_observe_release(cx);
                let owner = Self {
                    props,
                    style_projection: None,
                    content: None,
                    field_0,
                    field_1,
                    field_2,
                    field_3,
                    observer_value_0,
                    publication: p::PublicationQueue::new(),
                    view_epoch: p::view_epoch::ViewEpoch::default(),
                    ending: false,
                    cleanup_pending: 0,
                    cleanup_owner: None,
                    focus_handle: cx.focus_handle().tab_stop(true),
                    focus_events: p::FocusEvents::default(),
                    scope: scope.clone(),
                    retired: false,
                    tree,
                    parts_0_0,
                };
                owner
            })
        }

        pub fn set_style_projection(
            &mut self,
            style: impl Fn(&AdwCaptionProjection, &mut Sty) + 'static,
            cx: &mut Cx<Self>,
        ) {
            if self.retired || self.ending {
                p::release_after_update(cx, style);
                return;
            }
            p::replace_opt(cx, &mut self.style_projection, Some(Box::new(style)));
            cx.notify();
        }

        /// The text inside is the accessible name. Nested text must be a `gpui::Text`.
        pub fn set_content(
            &mut self,
            content: impl Fn(&mut g::Window, &mut g::App) -> g::AnyElement + 'static,
            cx: &mut Cx<Self>,
        ) {
            if self.retired || self.ending {
                p::release_after_update(cx, content);
                return;
            }
            p::replace_opt(cx, &mut self.content, Some(Box::new(content)));
            cx.notify();
        }

        pub fn child_scope(&self) -> ContextScope {
            let mut s = self.scope.clone();
            s.shared = self.scope.shared.with(&self.parts_0_0);
            s
        }

        pub fn rebind(
            &mut self,
            scope: &ContextScope,
            cx: &mut Cx<Self>,
        ) -> Result<(), MissingContext> {
            if scope.resolve_token.is_none() {
                return Err(MissingContext {
                    key: MissingContext::GPUI_STYLE_RESOLVER,
                    file: "proto-ui-04/src/adw-pressable.ts",
                    start: 3908,
                    end: 3985,
                });
            }
            if !self.retired && !self.ending {
                self.__pui_submit(AdwCaptionCommand::Sync(Some(scope.clone()), None), cx);
            }
            Ok(())
        }

        fn __pui_sync(
            &mut self,
            sc: Option<&ContextScope>,
            pr: Option<AdwCaptionProps>,
            cx: &mut Cx<Self>,
        ) {
            if self.retired || self.ending {
                return;
            }
            let moved = if let Some(scope) = sc {
                if self.scope.same(scope) {
                    false
                } else {
                    self.scope.withdraw(cx);
                    self.scope = scope.clone();
                    true
                }
            } else {
                false
            };
            let changed = if let Some(props) = pr {
                let c = self.props.label != props.label
                    || self.props.role != props.role
                    || self.props.variant != props.variant
                    || self.props.size != props.size
                    || self.props.selected != props.selected
                    || self.props.disabled != props.disabled
                    || self.props.popupOpen != props.popupOpen
                    || self.props.tabStop != props.tabStop
                    || self.props.menu != props.menu;
                self.props = props;
                moved || c
            } else {
                sc.is_none() || moved
            };
            if changed {
                p::begin_delivery(cx);
                let observer_changed_0 = {
                    let next = self.props.disabled;
                    let changed = self.observer_value_0 != next;
                    self.observer_value_0 = next;
                    changed
                };
                if observer_changed_0 {
                    self.publication.q.push_back(AdwCaptionCommand::Action10);
                }
                self.__pui_refresh(moved, cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
        }

        fn __pui_refresh(&mut self, moved: bool, cx: &mut Cx<Self>) {
            if self.retired || self.ending {
                return;
            }
        }

        pub fn projection(&self) -> AdwCaptionProjection {
            AdwCaptionProjection {
                held: Self::__pui_fn_8(self.props.disabled, self.field_3, self.props.popupOpen),
                hovered: Self::__pui_fn_9(self.props.disabled, self.field_2),
                focused: self.field_0,
            }
        }

        pub fn set_props(&mut self, props: AdwCaptionProps, cx: &mut Cx<Self>) -> ActionOutcome {
            self.__pui_submit(AdwCaptionCommand::Sync(None, Some(props)), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> AdwCaptionActions<'a, 'app> {
            AdwCaptionActions { owner: self, cx }
        }

        fn __pui_submit(&mut self, cmd: AdwCaptionCommand, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired || self.ending {
                return ActionOutcome::Disposed;
            }
            if self.publication.publishing {
                self.publication.q.push_back(cmd);
                return ActionOutcome::Queued;
            }
            self.__pui_run(cmd, cx)
        }

        fn __pui_resume(&mut self, cx: &mut Cx<Self>) {
            if self.retired {
                return;
            }
            self.publication.publishing = false;
            while !self.publication.publishing {
                let Some(cmd) = self.publication.q.pop_front() else {
                    break;
                };
                self.__pui_run(cmd, cx);
            }
            if !self.publication.publishing && self.publication.q.is_empty() {
                self.__pui_finish_cleanup(cx);
            }
        }

        fn __pui_run(&mut self, cmd: AdwCaptionCommand, cx: &mut Cx<Self>) -> ActionOutcome {
            match cmd {
                AdwCaptionCommand::Sync(s, p) => {
                    self.__pui_sync(s.as_ref(), p, cx);
                    ActionOutcome::Committed
                }
                AdwCaptionCommand::Unmounted10 => self.__pui_action_10(cx),
                AdwCaptionCommand::Action16 => self.__pui_action_16(cx),
                AdwCaptionCommand::Action10 => self.__pui_action_10(cx),
                AdwCaptionCommand::Action17 => self.__pui_action_17(cx),
                AdwCaptionCommand::Action18 => self.__pui_action_18(cx),
                AdwCaptionCommand::Action11 => self.__pui_action_11(cx),
                AdwCaptionCommand::Action19 => self.__pui_action_19(cx),
                AdwCaptionCommand::Value2(arg_0, reply) => {
                    reply.complete(self.__pui_value_2(cx, arg_0));
                    ActionOutcome::Committed
                }
                AdwCaptionCommand::Action87(arg_0, arg_1) => self.__pui_action_87(cx, arg_0, arg_1),
            }
        }

        fn __pui_action_16(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            pending_2.write(true);
            let mut changed = false;
            if let Some(next) = pending_2.finish() {
                changed |= self.field_2 != next;
                self.field_2 = next;
            }
            if changed {
                p::begin_delivery(cx);
                self.__pui_refresh(false, cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_10(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
            let mut pending_2 = p::PendingWrite::new(&self.field_2);
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            pending_2.write(false);
            pending_3.write(false);
            let mut changed = false;
            if let Some(next) = pending_2.finish() {
                changed |= self.field_2 != next;
                self.field_2 = next;
            }
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            if changed {
                p::begin_delivery(cx);
                self.__pui_refresh(false, cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_17(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            pending_3.write(true);
            let mut changed = false;
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            if changed {
                p::begin_delivery(cx);
                self.__pui_refresh(false, cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_18(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            pending_3.write(false);
            let mut changed = false;
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            if changed {
                p::begin_delivery(cx);
                self.__pui_refresh(false, cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_11(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
            let mut pending_3 = p::PendingWrite::new(&self.field_3);
            if self.props.disabled {
                return ActionOutcome::Committed;
            }
            pending_3.write(false);
            let local_1: AdwCaptionData2 = AdwCaptionData2 { selected: false };
            let mut changed = false;
            if let Some(next) = pending_3.finish() {
                changed |= self.field_3 != next;
                self.field_3 = next;
            }
            p::begin_delivery(cx);
            if changed {
                self.__pui_refresh(false, cx);
                cx.notify();
            }
            cx.emit(AdwCaptionSignal::activated(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_action_19(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
            ActionOutcome::Committed
        }

        fn __pui_value_2(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: AdwCaptionData1,
        ) -> p::ValueCompletion<bool> {
            if self.retired || self.ending {
                return p::ValueCompletion::Disposed;
            }
            let local_1: AdwCaptionData0 = AdwCaptionData0 {
                x: arg_0.x,
                y: arg_0.y,
            };
            p::begin_delivery(cx);
            cx.emit(AdwCaptionSignal::menuAsked(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            p::ValueCompletion::Committed(true)
        }

        fn __pui_submit_value_2(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: AdwCaptionData1,
            reply: p::ValueReply<bool>,
        ) {
            if self.retired {
                reply.complete(p::ValueCompletion::Disposed);
                return;
            }
            if self.publication.publishing {
                self.publication
                    .q
                    .push_back(AdwCaptionCommand::Value2(arg_0, reply));
                return;
            }
            reply.complete(self.__pui_value_2(cx, arg_0));
        }

        fn __pui_action_87(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: bool,
            arg_1: bool,
        ) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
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
                changed |= self.field_1 != next;
                self.field_1 = next;
            }
            if changed {
                p::begin_delivery(cx);
                self.__pui_refresh(false, cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_context_menu_intent(
            &mut self,
            cx: &mut Cx<Self>,
            sample: p::context_menu::ContextMenuIntent,
        ) -> bool {
            if self.retired || self.ending {
                return false;
            }
            let sample = AdwCaptionData1 {
                origin: String::from(sample.origin),
                x: sample.x,
                y: sample.y,
            };
            let (reply, receipt) = p::value_reply();
            self.__pui_submit_value_2(cx, sample, reply);
            match receipt.outcome().unwrap_or(p::ValueCompletion::Disposed) {
                p::ValueCompletion::Committed(taken) => taken,
                _ => false,
            }
        }

        fn __pui_focus_changed(&mut self, focused: bool, visible: bool, cx: &mut Cx<Self>) {
            if self.retired || self.ending {
                return;
            }
            p::dispatch_action(
                !self.retired && !self.ending,
                self,
                cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(AdwCaptionCommand::Action87(focused, visible), __pui_c)
                },
                |_, _| {},
            );
        }

        fn __pui_fn_8(p5: bool, f3: bool, p6: bool) -> bool {
            !p5 && (f3 || p6)
        }

        fn __pui_fn_9(p5: bool, f2: bool) -> bool {
            !p5 && f2
        }

        fn __pui_fn_60(p2: &str, p4: bool) -> bool {
            p2 == "flat" || p2 == "segment" && !p4
        }

        fn __pui_fn_83(p5: bool, f3: bool, p6: bool, f2: bool) -> g::ArcCow<'static, [Str]> {
            if Self::__pui_fn_8(p5, f3, p6) {
                return {
                    static T: &[Str] = &[
                        Str::new_static("flex"),
                        Str::new_static("items-center"),
                        Str::new_static("justify-center"),
                        Str::new_static("size-disc"),
                        Str::new_static("rounded-full"),
                        Str::new_static("bg-disc-active"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if Self::__pui_fn_9(p5, f2) {
                return {
                    static T: &[Str] = &[
                        Str::new_static("flex"),
                        Str::new_static("items-center"),
                        Str::new_static("justify-center"),
                        Str::new_static("size-disc"),
                        Str::new_static("rounded-full"),
                        Str::new_static("bg-disc-hover"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            {
                static T: &[Str] = &[
                    Str::new_static("flex"),
                    Str::new_static("items-center"),
                    Str::new_static("justify-center"),
                    Str::new_static("size-disc"),
                    Str::new_static("rounded-full"),
                    Str::new_static("bg-disc"),
                ];
                g::ArcCow::Borrowed(T)
            }
        }
    }

    impl g::Render for AdwCaption {
        fn render(&mut self, window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            if self.props.disabled && self.focus_handle.is_focused(window) {
                window.blur(cx);
            }
            self.focus_events
                .watch(&self.focus_handle, window, cx, Self::__pui_focus_changed);
            let __pui_context_menu = p::context_menu::ContextMenuInput::new(
                !(self.props.menu && !self.props.disabled),
                cx.weak_entity(),
                Self::__pui_context_menu_intent,
            );
            let __pui_cse_0 = self.props.role.as_str();
            let __pui_role = __pui_cse_0;
            let __pui_role = match __pui_role {
                "button" => g::Role::Button,
                "switch" => g::Role::Switch,
                "checkbox" => g::Role::CheckBox,
                "tab" => g::Role::Tab,
                "radio" => g::Role::RadioButton,
                "menuitem" => g::Role::MenuItem,
                "combobox" => g::Role::ComboBox,
                "option" => g::Role::ListBoxOption,
                _ => g::Role::Button,
            };
            let mut node = g::div().id(("AdwCaption", cx.entity_id())).role(__pui_role);
            node = node.aria_label(Str::from(self.props.label.as_str()));
            let __pui_cse_1 = self.props.size.as_str();
            let __pui_cse_3 = self.scope.resolve_token.as_deref();
            p::style_rules(
                &[
                    (
                        __pui_cse_1 == "default",
                        &[
                            "h-control",
                            "px-control-text",
                            "rounded-control",
                            "text-body",
                        ],
                    ),
                    (
                        __pui_cse_1 == "compact",
                        &[
                            "h-control-compact",
                            "px-control-compact",
                            "rounded-control-compact",
                            "text-body",
                        ],
                    ),
                    (__pui_cse_1 == "icon", &["size-control", "rounded-control"]),
                    (
                        __pui_cse_1 == "icon-compact",
                        &["size-control-compact", "rounded-control-compact"],
                    ),
                    (
                        __pui_cse_1 == "mini",
                        &["size-control-mini", "rounded-control-compact", "text-label"],
                    ),
                    (
                        __pui_cse_1 == "tile",
                        &["w-tile", "py-tile", "rounded-control"],
                    ),
                    (
                        __pui_cse_1 == "row",
                        &["min-h-row", "px-row", "w-full", "rounded-row", "text-body"],
                    ),
                    (
                        __pui_cse_1 == "card",
                        &["px-card", "py-card", "w-full", "rounded-control"],
                    ),
                    (
                        __pui_cse_1 == "inline",
                        &["px-inline", "rounded-inline", "text-body"],
                    ),
                    (__pui_cse_1 == "strip", &["size-strip", "rounded-inline"]),
                    (
                        __pui_cse_1 == "caption",
                        &[
                            "flex",
                            "items-center",
                            "justify-center",
                            "w-caption",
                            "h-full",
                        ],
                    ),
                    (__pui_cse_1 == "caption-wide", &["w-caption-wide", "h-full"]),
                ],
                __pui_cse_3,
                node.style(),
            );
            let __pui_cse_2 = self.props.variant.as_str();
            let __pui_cse_4 = Self::__pui_fn_60(__pui_cse_2, self.props.selected);
            p::style_rules(
                &[
                    (
                        __pui_cse_2 != "bare",
                        &["flex", "items-center", "justify-center", "text-foreground"],
                    ),
                    (__pui_cse_2 == "default", &["bg-control", "font-control"]),
                    (
                        __pui_cse_2 == "default"
                            && Self::__pui_fn_9(self.props.disabled, self.field_2),
                        &["bg-control-hover"],
                    ),
                    (
                        __pui_cse_2 == "default"
                            && (Self::__pui_fn_8(
                                self.props.disabled,
                                self.field_3,
                                self.props.popupOpen,
                            ) || self.props.selected),
                        &["bg-control-active"],
                    ),
                    (
                        __pui_cse_2 == "flat"
                            && self.props.selected
                            && __pui_cse_0 != "radio"
                            && __pui_cse_0 != "checkbox",
                        &["bg-flat-selected"],
                    ),
                    (
                        __pui_cse_2 == "caution",
                        &["bg-warning", "text-on-warning", "font-control"],
                    ),
                    (
                        __pui_cse_2 == "segment" && self.props.selected,
                        &["bg-raised", "shadow-raised"],
                    ),
                    (
                        __pui_cse_4 && Self::__pui_fn_9(self.props.disabled, self.field_2),
                        &["bg-flat-hover"],
                    ),
                    (
                        __pui_cse_4
                            && Self::__pui_fn_8(
                                self.props.disabled,
                                self.field_3,
                                self.props.popupOpen,
                            ),
                        &["bg-flat-active"],
                    ),
                    (
                        __pui_cse_2 == "close"
                            && Self::__pui_fn_9(self.props.disabled, self.field_2),
                        &["bg-close", "text-accent-foreground"],
                    ),
                    (
                        __pui_cse_2 == "suggested",
                        &["bg-accent", "text-accent-foreground", "font-control"],
                    ),
                    (
                        __pui_cse_2 == "destructive",
                        &["bg-destructive", "text-accent-foreground", "font-control"],
                    ),
                    (
                        __pui_cse_2 == "suggested"
                            && Self::__pui_fn_9(self.props.disabled, self.field_2),
                        &["bg-accent-hover"],
                    ),
                    (
                        __pui_cse_2 == "suggested"
                            && Self::__pui_fn_8(
                                self.props.disabled,
                                self.field_3,
                                self.props.popupOpen,
                            ),
                        &["bg-accent-active"],
                    ),
                    (
                        __pui_cse_2 == "destructive"
                            && Self::__pui_fn_9(self.props.disabled, self.field_2),
                        &["bg-destructive-hover"],
                    ),
                    (
                        __pui_cse_2 == "destructive"
                            && Self::__pui_fn_8(
                                self.props.disabled,
                                self.field_3,
                                self.props.popupOpen,
                            ),
                        &["bg-destructive-active"],
                    ),
                    (self.field_1, &["ring-focus"]),
                    (self.props.disabled, &["opacity-50"]),
                ],
                __pui_cse_3,
                node.style(),
            );
            if !self.props.disabled {
                node = node.track_focus(&self.focus_handle.clone().tab_stop(self.props.tabStop));
            }
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            let disabled = self.props.disabled;
            if !disabled {
                node = p::on_press(
                    node,
                    cx.listener(|view, _: &g::ClickEvent, _, cx| {
                        if view.retired || view.ending || view.props.disabled {
                            return;
                        }
                        p::dispatch_action(
                            !view.retired && !view.ending,
                            view,
                            cx,
                            move |__pui_v, __pui_c| {
                                __pui_v.__pui_submit(AdwCaptionCommand::Action11, __pui_c)
                            },
                            |_, _| {},
                        );
                    }),
                );
                node = node.on_any_mouse_down(cx.listener(
                    |view, ev: &g::MouseDownEvent, window, cx| {
                        if view.retired || view.ending || view.props.disabled {
                            return;
                        }
                        p::dispatch_action(
                            !view.retired && !view.ending,
                            view,
                            cx,
                            move |__pui_v, __pui_c| {
                                __pui_v.__pui_submit(AdwCaptionCommand::Action17, __pui_c)
                            },
                            |_, _| {},
                        );
                    },
                ));
                node.interactivity().on_any_mouse_up(cx.listener(
                    |view, ev: &g::MouseUpEvent, window, cx| {
                        if view.retired || view.ending || view.props.disabled {
                            return;
                        }
                        p::dispatch_action(
                            !view.retired && !view.ending,
                            view,
                            cx,
                            move |__pui_v, __pui_c| {
                                __pui_v.__pui_submit(AdwCaptionCommand::Action18, __pui_c)
                            },
                            |_, _| {},
                        );
                    },
                ));
            }
            node = node.on_key_down(__pui_context_menu.keys());
            node = node.child({
                let mut node = g::div();
                if let Some(r) = &self.scope.resolve_token {
                    let tokens = Self::__pui_fn_83(
                        self.props.disabled,
                        self.field_3,
                        self.props.popupOpen,
                        self.field_2,
                    );
                    for t in tokens.iter() {
                        r(t.as_str(), node.style());
                    }
                }
                node = node.children(
                    self.content
                        .as_ref()
                        .map(|content| p::slot_text(content(window, cx))),
                );
                node
            });
            let view = p::input_boundary::global_keys(
                p::input_boundary::press_interruption(
                    p::input_boundary::pointer_boundary(
                        p::button_availability(node, disabled),
                        cx.listener(
                            |view, ev: &p::input_boundary::PointerBoundaryEvent, window, cx| {
                                if view.retired || view.ending || view.props.disabled {
                                    return;
                                }
                                if ev.entered {
                                    p::dispatch_action(
                                        !view.retired && !view.ending,
                                        view,
                                        cx,
                                        move |__pui_v, __pui_c| {
                                            __pui_v
                                                .__pui_submit(AdwCaptionCommand::Action16, __pui_c)
                                        },
                                        |_, _| {},
                                    );
                                } else {
                                    p::dispatch_action(
                                        !view.retired && !view.ending,
                                        view,
                                        cx,
                                        move |__pui_v, __pui_c| {
                                            __pui_v
                                                .__pui_submit(AdwCaptionCommand::Action10, __pui_c)
                                        },
                                        |_, _| {},
                                    );
                                }
                            },
                        ),
                    ),
                    cx.listener(|view, ev: &p::input_boundary::Interruption, window, cx| {
                        if view.retired || view.ending || view.props.disabled {
                            return;
                        }
                        if *ev == p::input_boundary::Interruption::Dragged {
                            p::dispatch_action(
                                !view.retired && !view.ending,
                                view,
                                cx,
                                move |__pui_v, __pui_c| {
                                    __pui_v.__pui_submit(AdwCaptionCommand::Action10, __pui_c)
                                },
                                |_, _| {},
                            );
                        }
                        p::dispatch_action(
                            !view.retired && !view.ending,
                            view,
                            cx,
                            move |__pui_v, __pui_c| {
                                __pui_v.__pui_submit(AdwCaptionCommand::Action10, __pui_c)
                            },
                            |_, _| {},
                        );
                    }),
                ),
                Some(self.focus_handle.clone()),
                cx.listener(|view, ev: &p::input_boundary::GlobalKeyEvent, window, cx| {
                    if view.retired || view.ending || view.props.disabled {
                        return;
                    }
                    let input_0 = AdwCaptionData3 {
                        altKey: ev.keystroke.modifiers.alt,
                        code: String::new(),
                        ctrlKey: ev.keystroke.modifiers.control,
                        key: p::portable_key(&ev.keystroke),
                        metaKey: ev.keystroke.modifiers.platform,
                        repeat: false,
                        shiftKey: ev.keystroke.modifiers.shift,
                    };
                    if view.field_0
                        && ((&input_0).key.as_str() == " " || (&input_0).key.as_str() == "Enter")
                    {
                        ev.prevent_used_default();
                    }
                    p::dispatch_action(
                        !view.retired && !view.ending,
                        view,
                        cx,
                        move |__pui_v, __pui_c| {
                            __pui_v.__pui_submit(AdwCaptionCommand::Action19, __pui_c)
                        },
                        |_, _| {},
                    );
                }),
            );
            if self.retired || self.ending {
                view.into_any_element()
            } else {
                p::view_epoch::view_epoch(
                    __pui_context_menu.place(an::root(
                        an::part(
                            view,
                            Some(self.parts_0_0.clone()),
                            cx.entity_id(),
                            __PuiPart0_0 {},
                        ),
                        &self.tree,
                    )),
                    self.view_epoch.clone(),
                    cx.entity(),
                    Self::__pui_unmounted,
                )
                .into_any_element()
            }
        }
    }
}

pub use self::__pui_generated::*;
