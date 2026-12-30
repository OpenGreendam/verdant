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
    use ::proto_ui_gpui_support::{self as p, context as pc, ActionOutcome};

    type Cx<'a, T> = g::Context<'a, T>;
    type Str = g::SharedString;
    type Sty = g::StyleRefinement;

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
    pub struct AdwScaleProps {
        pub shape: String,
        pub at: f64,
        pub start: f64,
        pub end: f64,
        pub extent: f64,
        pub active: bool,
        pub focused: bool,
    }

    impl AdwScaleProps {
        pub fn new() -> Self {
            Self {
                shape: String::from("horizontal"),
                at: 0.0,
                start: 0.0,
                end: 0.0,
                extent: 0.0,
                active: false,
                focused: false,
            }
        }
    }

    impl Default for AdwScaleProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct AdwScaleProjection {
        at: f64,
        start: f64,
        end: f64,
        extent: f64,
    }

    impl AdwScaleProjection {
        pub fn at(&self) -> f64 {
            self.at
        }

        pub fn start(&self) -> f64 {
            self.start
        }

        pub fn end(&self) -> f64 {
            self.end
        }

        pub fn extent(&self) -> f64 {
            self.extent
        }
    }

    pub struct AdwScale {
        props: AdwScaleProps,
        style_projection: Option<Box<dyn Fn(&AdwScaleProjection, &mut Sty)>>,
        content: Option<Box<dyn Fn(&mut g::Window, &mut g::App) -> g::AnyElement>>,
        field_0: bool,
        publication: p::PublicationQueue<AdwScaleCommand>,
        view_epoch: p::view_epoch::ViewEpoch,
        ending: bool,
        cleanup_pending: usize,
        cleanup_owner: Option<g::Entity<Self>>,
        scope: ContextScope,
        retired: bool,
    }

    enum AdwScaleCommand {
        Sync(Option<ContextScope>, Option<AdwScaleProps>),
        Unmounted5,
        Action6,
        Action5,
    }

    impl AdwScale {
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
            self.publication.q.push_back(AdwScaleCommand::Unmounted5);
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
            props: AdwScaleProps,
            scope: &ContextScope,
            app: &mut g::App,
        ) -> Result<g::Entity<Self>, MissingContext> {
            if scope.resolve_token.is_none() {
                return Err(MissingContext {
                    key: MissingContext::GPUI_STYLE_RESOLVER,
                    file: "proto-ui-04/src/adw-scale.proto.ts",
                    start: 3615,
                    end: 3693,
                });
            }
            Ok(Self::__pui_mount(props, scope, app))
        }

        fn __pui_mount(
            props: AdwScaleProps,
            scope: &ContextScope,
            app: &mut g::App,
        ) -> g::Entity<Self> {
            use g::AppContext as _;
            app.new(|cx| {
                let field_0 = false;
                Self::__pui_observe_release(cx);
                let owner = Self {
                    props,
                    style_projection: None,
                    content: None,
                    field_0,
                    publication: p::PublicationQueue::new(),
                    view_epoch: p::view_epoch::ViewEpoch::default(),
                    ending: false,
                    cleanup_pending: 0,
                    cleanup_owner: None,
                    scope: scope.clone(),
                    retired: false,
                };
                owner
            })
        }

        pub fn set_style_projection(
            &mut self,
            style: impl Fn(&AdwScaleProjection, &mut Sty) + 'static,
            cx: &mut Cx<Self>,
        ) {
            if self.retired || self.ending {
                p::release_after_update(cx, style);
                return;
            }
            p::replace_opt(cx, &mut self.style_projection, Some(Box::new(style)));
            cx.notify();
        }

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
            self.scope.clone()
        }

        pub fn rebind(
            &mut self,
            scope: &ContextScope,
            cx: &mut Cx<Self>,
        ) -> Result<(), MissingContext> {
            if scope.resolve_token.is_none() {
                return Err(MissingContext {
                    key: MissingContext::GPUI_STYLE_RESOLVER,
                    file: "proto-ui-04/src/adw-scale.proto.ts",
                    start: 3615,
                    end: 3693,
                });
            }
            if !self.retired && !self.ending {
                self.__pui_submit(AdwScaleCommand::Sync(Some(scope.clone()), None), cx);
            }
            Ok(())
        }

        fn __pui_sync(
            &mut self,
            sc: Option<&ContextScope>,
            pr: Option<AdwScaleProps>,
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
                let c = self.props.shape != props.shape
                    || p::diff_f64(self.props.at, props.at)
                    || p::diff_f64(self.props.start, props.start)
                    || p::diff_f64(self.props.end, props.end)
                    || p::diff_f64(self.props.extent, props.extent)
                    || self.props.active != props.active
                    || self.props.focused != props.focused;
                self.props = props;
                moved || c
            } else {
                sc.is_none() || moved
            };
            if changed {
                p::begin_delivery(cx);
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

        pub fn projection(&self) -> AdwScaleProjection {
            AdwScaleProjection {
                at: self.props.at,
                start: self.props.start,
                end: self.props.end,
                extent: self.props.extent,
            }
        }

        pub fn set_props(&mut self, props: AdwScaleProps, cx: &mut Cx<Self>) -> ActionOutcome {
            self.__pui_submit(AdwScaleCommand::Sync(None, Some(props)), cx)
        }

        fn __pui_submit(&mut self, cmd: AdwScaleCommand, cx: &mut Cx<Self>) -> ActionOutcome {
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

        fn __pui_run(&mut self, cmd: AdwScaleCommand, cx: &mut Cx<Self>) -> ActionOutcome {
            match cmd {
                AdwScaleCommand::Sync(s, p) => {
                    self.__pui_sync(s.as_ref(), p, cx);
                    ActionOutcome::Committed
                }
                AdwScaleCommand::Unmounted5 => self.__pui_action_5(cx),
                AdwScaleCommand::Action6 => self.__pui_action_6(cx),
                AdwScaleCommand::Action5 => self.__pui_action_5(cx),
            }
        }

        fn __pui_action_6(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
            let __prev_0 = self.field_0;
            self.field_0 = true;
            if __prev_0 != self.field_0 {
                p::begin_delivery(cx);
                self.__pui_refresh(false, cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_action_5(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
            let __prev_0 = self.field_0;
            self.field_0 = false;
            if __prev_0 != self.field_0 {
                p::begin_delivery(cx);
                self.__pui_refresh(false, cx);
                cx.notify();
                self.publication.mark(cx, true, Self::__pui_resume);
            }
            ActionOutcome::Committed
        }

        fn __pui_fn_16(arg_0: &str) -> g::ArcCow<'static, [Str]> {
            if arg_0 == "horizontal" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("scale-trough-x"),
                        Str::new_static("bg-trough"),
                        Str::new_static("rounded-trough"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 == "vertical" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("scale-trough-y"),
                        Str::new_static("bg-trough"),
                        Str::new_static("rounded-trough"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 == "scrollbar" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("scale-all"),
                        Str::new_static("bg-scrollbar"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            {
                static T: &[Str] = &[Str::new_static("hidden")];
                g::ArcCow::Borrowed(T)
            }
        }

        fn __pui_fn_18(arg_0: &str, arg_1: f64, arg_2: f64) -> g::ArcCow<'static, [Str]> {
            if arg_1 >= arg_2 {
                return {
                    static T: &[Str] = &[Str::new_static("hidden")];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 == "horizontal" {
                return if arg_1 == 0.0 {
                    {
                        static T: &[Str] = &[
                            Str::new_static("absolute"),
                            Str::new_static("scale-fill-x"),
                            Str::new_static("scale-lead-x"),
                            Str::new_static("scale-right-[var(--pui-end)]"),
                            Str::new_static("bg-accent"),
                            Str::new_static("rounded-trough"),
                        ];
                        g::ArcCow::Borrowed(T)
                    }
                } else {
                    {
                        static T: &[Str] = &[
                            Str::new_static("absolute"),
                            Str::new_static("scale-fill-x"),
                            Str::new_static("scale-left-[var(--pui-start)]"),
                            Str::new_static("scale-right-[var(--pui-end)]"),
                            Str::new_static("bg-accent"),
                        ];
                        g::ArcCow::Borrowed(T)
                    }
                };
            }
            if arg_0 == "vertical" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("scale-fill-y"),
                        Str::new_static("scale-top-[var(--pui-start)]"),
                        Str::new_static("bg-accent"),
                        Str::new_static("rounded-trough"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            {
                static T: &[Str] = &[Str::new_static("hidden")];
                g::ArcCow::Borrowed(T)
            }
        }

        fn __pui_fn_20(arg_0: &str, arg_1: bool, arg_2: bool) -> g::ArcCow<'static, [Str]> {
            if arg_0 == "horizontal" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("scale-thumb-x"),
                        Str::new_static("scale-left-[var(--pui-at)]"),
                        Str::new_static("bg-thumb"),
                        Str::new_static("rounded-full"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 == "vertical" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("scale-thumb-y"),
                        Str::new_static("scale-top-[var(--pui-at)]"),
                        Str::new_static("bg-thumb"),
                        Str::new_static("rounded-full"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 == "scrollbar" {
                return if arg_2 {
                    {
                        static T: &[Str] = &[
                            Str::new_static("absolute"),
                            Str::new_static("scale-bar"),
                            Str::new_static("scale-left-[var(--pui-at)]"),
                            Str::new_static("scale-width-[var(--pui-extent)]"),
                            Str::new_static("bg-bar-active"),
                        ];
                        g::ArcCow::Borrowed(T)
                    }
                } else {
                    if arg_1 {
                        {
                            static T: &[Str] = &[
                                Str::new_static("absolute"),
                                Str::new_static("scale-bar"),
                                Str::new_static("scale-left-[var(--pui-at)]"),
                                Str::new_static("scale-width-[var(--pui-extent)]"),
                                Str::new_static("bg-bar-hover"),
                            ];
                            g::ArcCow::Borrowed(T)
                        }
                    } else {
                        {
                            static T: &[Str] = &[
                                Str::new_static("absolute"),
                                Str::new_static("scale-bar"),
                                Str::new_static("scale-left-[var(--pui-at)]"),
                                Str::new_static("scale-width-[var(--pui-extent)]"),
                                Str::new_static("bg-bar"),
                            ];
                            g::ArcCow::Borrowed(T)
                        }
                    }
                };
            }
            if arg_0 == "splitter-x" {
                return if arg_2 {
                    {
                        static T: &[Str] = &[
                            Str::new_static("absolute"),
                            Str::new_static("scale-line-x-active"),
                            Str::new_static("bg-accent"),
                        ];
                        g::ArcCow::Borrowed(T)
                    }
                } else {
                    if arg_1 {
                        {
                            static T: &[Str] = &[
                                Str::new_static("absolute"),
                                Str::new_static("scale-line-x"),
                                Str::new_static("bg-accent"),
                            ];
                            g::ArcCow::Borrowed(T)
                        }
                    } else {
                        {
                            static T: &[Str] = &[
                                Str::new_static("absolute"),
                                Str::new_static("scale-line-x"),
                                Str::new_static("bg-line"),
                            ];
                            g::ArcCow::Borrowed(T)
                        }
                    }
                };
            }
            if arg_2 {
                {
                    static T: &[Str] = &[
                        Str::new_static("absolute"),
                        Str::new_static("scale-line-y-active"),
                        Str::new_static("bg-accent"),
                    ];
                    g::ArcCow::Borrowed(T)
                }
            } else {
                if arg_1 {
                    {
                        static T: &[Str] = &[
                            Str::new_static("absolute"),
                            Str::new_static("scale-line-y"),
                            Str::new_static("bg-accent"),
                        ];
                        g::ArcCow::Borrowed(T)
                    }
                } else {
                    {
                        static T: &[Str] = &[
                            Str::new_static("absolute"),
                            Str::new_static("scale-line-y"),
                            Str::new_static("bg-line"),
                        ];
                        g::ArcCow::Borrowed(T)
                    }
                }
            }
        }
    }

    impl g::Render for AdwScale {
        fn render(&mut self, window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let mut node = g::div().id(("AdwScale", cx.entity_id()));
            p::style_tokens_vars(
                &["relative", "size-full", "rounded-inline"],
                &[
                    ("--pui-end", p::format_number(self.props.end)),
                    ("--pui-start", p::format_number(self.props.start)),
                    ("--pui-at", p::format_number(self.props.at)),
                    ("--pui-extent", p::format_number(self.props.extent)),
                ],
                self.scope.resolve_token.as_deref(),
                node.style(),
            );
            if self.props.shape.as_str() == "splitter-x" {
                p::style_tokens_vars(
                    &["cursor-ew-resize"],
                    &[
                        ("--pui-end", p::format_number(self.props.end)),
                        ("--pui-start", p::format_number(self.props.start)),
                        ("--pui-at", p::format_number(self.props.at)),
                        ("--pui-extent", p::format_number(self.props.extent)),
                    ],
                    self.scope.resolve_token.as_deref(),
                    node.style(),
                );
            }
            if self.props.shape.as_str() == "splitter-y" {
                p::style_tokens_vars(
                    &["cursor-ns-resize"],
                    &[
                        ("--pui-end", p::format_number(self.props.end)),
                        ("--pui-start", p::format_number(self.props.start)),
                        ("--pui-at", p::format_number(self.props.at)),
                        ("--pui-extent", p::format_number(self.props.extent)),
                    ],
                    self.scope.resolve_token.as_deref(),
                    node.style(),
                );
            }
            if self.props.focused
                && self.props.shape.as_str() != "splitter-x"
                && self.props.shape.as_str() != "splitter-y"
            {
                p::style_tokens_vars(
                    &["ring-focus"],
                    &[
                        ("--pui-end", p::format_number(self.props.end)),
                        ("--pui-start", p::format_number(self.props.start)),
                        ("--pui-at", p::format_number(self.props.at)),
                        ("--pui-extent", p::format_number(self.props.extent)),
                    ],
                    self.scope.resolve_token.as_deref(),
                    node.style(),
                );
            }
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.children(self.content.as_ref().map(|content| content(window, cx)));
            node = node.child({
                let mut node = g::div();
                if let Some(r) = &self.scope.resolve_token {
                    let tokens = Self::__pui_fn_16(self.props.shape.as_str());
                    for t in tokens.iter() {
                        p::style_token_vars(
                            t.as_str(),
                            &[
                                ("--pui-end", p::format_number(self.props.end)),
                                ("--pui-start", p::format_number(self.props.start)),
                                ("--pui-at", p::format_number(self.props.at)),
                                ("--pui-extent", p::format_number(self.props.extent)),
                            ],
                            Some(r.as_ref()),
                            node.style(),
                        );
                    }
                }
                node
            });
            node = node.child({
                let mut node = g::div();
                if let Some(r) = &self.scope.resolve_token {
                    let tokens = if self.props.shape.as_str() == "horizontal" {
                        {
                            static T: &[Str] =
                                &[Str::new_static("absolute"), Str::new_static("scale-way-x")];
                            g::ArcCow::Borrowed(T)
                        }
                    } else {
                        if self.props.shape.as_str() == "vertical" {
                            {
                                static T: &[Str] =
                                    &[Str::new_static("absolute"), Str::new_static("scale-way-y")];
                                g::ArcCow::Borrowed(T)
                            }
                        } else {
                            {
                                static T: &[Str] =
                                    &[Str::new_static("absolute"), Str::new_static("scale-all")];
                                g::ArcCow::Borrowed(T)
                            }
                        }
                    };
                    for t in tokens.iter() {
                        p::style_token_vars(
                            t.as_str(),
                            &[
                                ("--pui-end", p::format_number(self.props.end)),
                                ("--pui-start", p::format_number(self.props.start)),
                                ("--pui-at", p::format_number(self.props.at)),
                                ("--pui-extent", p::format_number(self.props.extent)),
                            ],
                            Some(r.as_ref()),
                            node.style(),
                        );
                    }
                }
                node = node.child({
                    let mut node = g::div();
                    if let Some(r) = &self.scope.resolve_token {
                        let tokens = Self::__pui_fn_18(
                            self.props.shape.as_str(),
                            self.props.start,
                            self.props.end,
                        );
                        for t in tokens.iter() {
                            p::style_token_vars(
                                t.as_str(),
                                &[
                                    ("--pui-end", p::format_number(self.props.end)),
                                    ("--pui-start", p::format_number(self.props.start)),
                                    ("--pui-at", p::format_number(self.props.at)),
                                    ("--pui-extent", p::format_number(self.props.extent)),
                                ],
                                Some(r.as_ref()),
                                node.style(),
                            );
                        }
                    }
                    node
                });
                node = node.child({
                    let mut node = g::div();
                    if let Some(r) = &self.scope.resolve_token {
                        let tokens = Self::__pui_fn_20(
                            self.props.shape.as_str(),
                            self.field_0,
                            self.props.active || self.props.focused,
                        );
                        for t in tokens.iter() {
                            p::style_token_vars(
                                t.as_str(),
                                &[
                                    ("--pui-end", p::format_number(self.props.end)),
                                    ("--pui-start", p::format_number(self.props.start)),
                                    ("--pui-at", p::format_number(self.props.at)),
                                    ("--pui-extent", p::format_number(self.props.extent)),
                                ],
                                Some(r.as_ref()),
                                node.style(),
                            );
                        }
                    }
                    node
                });
                node
            });
            let view = p::input_boundary::press_interruption(
                p::input_boundary::pointer_boundary(
                    node,
                    cx.listener(
                        |view, ev: &p::input_boundary::PointerBoundaryEvent, window, cx| {
                            if view.retired || view.ending {
                                return;
                            }
                            if ev.entered {
                                p::dispatch_action(
                                    !view.retired && !view.ending,
                                    view,
                                    cx,
                                    move |__pui_v, __pui_c| {
                                        __pui_v.__pui_submit(AdwScaleCommand::Action6, __pui_c)
                                    },
                                    |_, _| {},
                                );
                            } else {
                                p::dispatch_action(
                                    !view.retired && !view.ending,
                                    view,
                                    cx,
                                    move |__pui_v, __pui_c| {
                                        __pui_v.__pui_submit(AdwScaleCommand::Action5, __pui_c)
                                    },
                                    |_, _| {},
                                );
                            }
                        },
                    ),
                ),
                cx.listener(|view, ev: &p::input_boundary::Interruption, window, cx| {
                    if view.retired || view.ending {
                        return;
                    }
                    if *ev == p::input_boundary::Interruption::Dragged {
                        p::dispatch_action(
                            !view.retired && !view.ending,
                            view,
                            cx,
                            move |__pui_v, __pui_c| {
                                __pui_v.__pui_submit(AdwScaleCommand::Action5, __pui_c)
                            },
                            |_, _| {},
                        );
                    }
                }),
            );
            if self.retired || self.ending {
                view.into_any_element()
            } else {
                p::view_epoch::view_epoch(
                    view,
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
