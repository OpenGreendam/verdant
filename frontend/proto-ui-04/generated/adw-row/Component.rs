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
    pub struct AdwRowData0 {
        pub x: f64,
        pub y: f64,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct AdwRowData1 {
        pub origin: String,
        pub x: f64,
        pub y: f64,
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
    pub struct AdwRowProps {
        pub variant: String,
        pub selected: bool,
        pub current: bool,
        pub disabled: bool,
        pub menu: bool,
    }

    impl AdwRowProps {
        pub fn new() -> Self {
            Self {
                variant: String::from("list"),
                selected: false,
                current: false,
                disabled: false,
                menu: false,
            }
        }
    }

    impl Default for AdwRowProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct AdwRowProjection {}

    impl AdwRowProjection {}

    #[derive(Clone, Debug)]
    pub enum AdwRowSignal {
        menuAsked(AdwRowData0),
    }

    impl g::EventEmitter<AdwRowSignal> for AdwRow {}

    pub struct AdwRow {
        props: AdwRowProps,
        style_projection: Option<Box<dyn Fn(&AdwRowProjection, &mut Sty)>>,
        content: Option<Box<dyn Fn(&mut g::Window, &mut g::App) -> g::AnyElement>>,
        field_0: bool,
        field_1: bool,
        observer_value_0: bool,
        publication: p::PublicationQueue<AdwRowCommand>,
        view_epoch: p::view_epoch::ViewEpoch,
        ending: bool,
        cleanup_pending: usize,
        cleanup_owner: Option<g::Entity<Self>>,
        scope: ContextScope,
        retired: bool,
        tree: an::Tree,
        parts_0_0: g::Entity<an::Parts<__PuiPart0_0>>,
    }

    enum AdwRowCommand {
        Sync(Option<ContextScope>, Option<AdwRowProps>),
        Unmounted10,
        Action12,
        Action10,
        Action13,
        Action14,
        Value2(AdwRowData1, p::ValueReply<bool>),
    }

    impl AdwRow {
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
            self.publication.q.push_back(AdwRowCommand::Unmounted10);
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
            props: AdwRowProps,
            scope: &ContextScope,
            app: &mut g::App,
        ) -> Result<g::Entity<Self>, MissingContext> {
            if scope.resolve_token.is_none() {
                return Err(MissingContext {
                    key: MissingContext::GPUI_STYLE_RESOLVER,
                    file: "proto-ui-04/src/adw-row.proto.ts",
                    start: 2743,
                    end: 2823,
                });
            }
            Ok(Self::__pui_mount(props, scope, app))
        }

        fn __pui_mount(
            props: AdwRowProps,
            scope: &ContextScope,
            app: &mut g::App,
        ) -> g::Entity<Self> {
            use g::AppContext as _;
            app.new(|cx| {
                let field_0 = false;
                let field_1 = false;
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
                    observer_value_0,
                    publication: p::PublicationQueue::new(),
                    view_epoch: p::view_epoch::ViewEpoch::default(),
                    ending: false,
                    cleanup_pending: 0,
                    cleanup_owner: None,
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
            style: impl Fn(&AdwRowProjection, &mut Sty) + 'static,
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
                    file: "proto-ui-04/src/adw-row.proto.ts",
                    start: 2743,
                    end: 2823,
                });
            }
            if !self.retired && !self.ending {
                self.__pui_submit(AdwRowCommand::Sync(Some(scope.clone()), None), cx);
            }
            Ok(())
        }

        fn __pui_sync(
            &mut self,
            sc: Option<&ContextScope>,
            pr: Option<AdwRowProps>,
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
                let c = self.props.variant != props.variant
                    || self.props.selected != props.selected
                    || self.props.current != props.current
                    || self.props.disabled != props.disabled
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
                    self.publication.q.push_back(AdwRowCommand::Action10);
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

        pub fn projection(&self) -> AdwRowProjection {
            AdwRowProjection {}
        }

        pub fn set_props(&mut self, props: AdwRowProps, cx: &mut Cx<Self>) -> ActionOutcome {
            self.__pui_submit(AdwRowCommand::Sync(None, Some(props)), cx)
        }

        fn __pui_submit(&mut self, cmd: AdwRowCommand, cx: &mut Cx<Self>) -> ActionOutcome {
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

        fn __pui_run(&mut self, cmd: AdwRowCommand, cx: &mut Cx<Self>) -> ActionOutcome {
            match cmd {
                AdwRowCommand::Sync(s, p) => {
                    self.__pui_sync(s.as_ref(), p, cx);
                    ActionOutcome::Committed
                }
                AdwRowCommand::Unmounted10 => self.__pui_action_10(cx),
                AdwRowCommand::Action12 => self.__pui_action_12(cx),
                AdwRowCommand::Action10 => self.__pui_action_10(cx),
                AdwRowCommand::Action13 => self.__pui_action_13(cx),
                AdwRowCommand::Action14 => self.__pui_action_14(cx),
                AdwRowCommand::Value2(arg_0, reply) => {
                    reply.complete(self.__pui_value_2(cx, arg_0));
                    ActionOutcome::Committed
                }
            }
        }

        fn __pui_action_12(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            pending_0.write(true);
            let mut changed = false;
            if let Some(next) = pending_0.finish() {
                changed |= self.field_0 != next;
                self.field_0 = next;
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
            let mut pending_0 = p::PendingWrite::new(&self.field_0);
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            pending_0.write(false);
            pending_1.write(false);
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

        fn __pui_action_13(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            pending_1.write(true);
            let mut changed = false;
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

        fn __pui_action_14(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            if self.retired {
                return ActionOutcome::Disposed;
            }
            let mut pending_1 = p::PendingWrite::new(&self.field_1);
            pending_1.write(false);
            let mut changed = false;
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

        fn __pui_value_2(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: AdwRowData1,
        ) -> p::ValueCompletion<bool> {
            if self.retired || self.ending {
                return p::ValueCompletion::Disposed;
            }
            let local_1: AdwRowData0 = AdwRowData0 {
                x: arg_0.x,
                y: arg_0.y,
            };
            p::begin_delivery(cx);
            cx.emit(AdwRowSignal::menuAsked(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            p::ValueCompletion::Committed(true)
        }

        fn __pui_submit_value_2(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: AdwRowData1,
            reply: p::ValueReply<bool>,
        ) {
            if self.retired {
                reply.complete(p::ValueCompletion::Disposed);
                return;
            }
            if self.publication.publishing {
                self.publication
                    .q
                    .push_back(AdwRowCommand::Value2(arg_0, reply));
                return;
            }
            reply.complete(self.__pui_value_2(cx, arg_0));
        }

        fn __pui_context_menu_intent(
            &mut self,
            cx: &mut Cx<Self>,
            sample: p::context_menu::ContextMenuIntent,
        ) -> bool {
            if self.retired || self.ending {
                return false;
            }
            let sample = AdwRowData1 {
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

        fn __pui_fn_6(p0: &str) -> bool {
            p0 == "track" || p0 == "strip"
        }
    }

    impl g::Render for AdwRow {
        fn render(&mut self, window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let __pui_context_menu = p::context_menu::ContextMenuInput::new(
                !(self.props.menu && !self.props.disabled),
                cx.weak_entity(),
                Self::__pui_context_menu_intent,
            );
            let mut node = g::div().id(("AdwRow", cx.entity_id()));
            let __pui_cse_0 = self.props.variant.as_str();
            p::style_rules(
                &[
                    (
                        __pui_cse_0 == "list",
                        &[
                            "flex",
                            "items-center",
                            "w-full",
                            "px-row",
                            "py-row",
                            "rounded-control",
                        ],
                    ),
                    (
                        __pui_cse_0 == "table",
                        &[
                            "flex",
                            "items-center",
                            "w-full",
                            "h-control",
                            "px-row",
                            "border-row",
                            "bg-surface",
                            "text-body",
                        ],
                    ),
                    (
                        __pui_cse_0 == "menu",
                        &[
                            "flex",
                            "items-center",
                            "w-full",
                            "h-menu-item",
                            "px-menu-item",
                            "rounded-control",
                        ],
                    ),
                    (
                        __pui_cse_0 == "track",
                        &[
                            "flex",
                            "items-center",
                            "size-full",
                            "px-track",
                            "border-row",
                            "bg-surface",
                        ],
                    ),
                    (
                        __pui_cse_0 == "strip",
                        &["flex", "size-full", "p-strip", "rounded-card", "bg-card"],
                    ),
                    (
                        !self.props.disabled && !Self::__pui_fn_6(__pui_cse_0) && self.field_0,
                        &["bg-flat-hover"],
                    ),
                    (
                        !self.props.disabled
                            && !Self::__pui_fn_6(__pui_cse_0)
                            && self.props.current,
                        &["bg-flat-current"],
                    ),
                    (
                        self.props.selected && __pui_cse_0 == "list",
                        &["bg-flat-selected"],
                    ),
                    (
                        self.props.selected && (__pui_cse_0 == "table" || __pui_cse_0 == "track"),
                        &["bg-surface-selected"],
                    ),
                    (
                        self.props.selected && __pui_cse_0 == "strip",
                        &["bg-card-selected"],
                    ),
                    (
                        !self.props.disabled && !Self::__pui_fn_6(__pui_cse_0) && self.field_1,
                        &["bg-flat-active"],
                    ),
                    (self.props.disabled, &["text-disabled"]),
                ],
                self.scope.resolve_token.as_deref(),
                node.style(),
            );
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node =
                node.on_any_mouse_down(cx.listener(|view, ev: &g::MouseDownEvent, window, cx| {
                    if view.retired || view.ending {
                        return;
                    }
                    p::dispatch_action(
                        !view.retired && !view.ending,
                        view,
                        cx,
                        move |__pui_v, __pui_c| {
                            __pui_v.__pui_submit(AdwRowCommand::Action13, __pui_c)
                        },
                        |_, _| {},
                    );
                }));
            node.interactivity().on_any_mouse_up(cx.listener(
                |view, ev: &g::MouseUpEvent, window, cx| {
                    if view.retired || view.ending {
                        return;
                    }
                    p::dispatch_action(
                        !view.retired && !view.ending,
                        view,
                        cx,
                        move |__pui_v, __pui_c| {
                            __pui_v.__pui_submit(AdwRowCommand::Action14, __pui_c)
                        },
                        |_, _| {},
                    );
                },
            ));
            node = node.on_key_down(__pui_context_menu.keys());
            node = node.children(self.content.as_ref().map(|content| content(window, cx)));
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
                                        __pui_v.__pui_submit(AdwRowCommand::Action12, __pui_c)
                                    },
                                    |_, _| {},
                                );
                            } else {
                                p::dispatch_action(
                                    !view.retired && !view.ending,
                                    view,
                                    cx,
                                    move |__pui_v, __pui_c| {
                                        __pui_v.__pui_submit(AdwRowCommand::Action10, __pui_c)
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
                                __pui_v.__pui_submit(AdwRowCommand::Action10, __pui_c)
                            },
                            |_, _| {},
                        );
                    }
                    p::dispatch_action(
                        !view.retired && !view.ending,
                        view,
                        cx,
                        move |__pui_v, __pui_c| {
                            __pui_v.__pui_submit(AdwRowCommand::Action10, __pui_c)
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
