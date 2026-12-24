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
    pub struct VerdantRuntimeStatusData0 {
        pub open: bool,
    }

    fn __pui_changed_0(l: &VerdantRuntimeStatusData0, r: &VerdantRuntimeStatusData0) -> bool {
        l.open != r.open
    }

    #[derive(Clone, Debug)]
    pub struct VerdantRuntimeStatusProps {
        pub label: String,
        pub tone: String,
    }

    impl VerdantRuntimeStatusProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
                tone: String::from("neutral"),
            }
        }
    }

    impl Default for VerdantRuntimeStatusProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantRuntimeStatusProjection {
        label: String,
        tone: String,
    }

    impl VerdantRuntimeStatusProjection {
        pub fn label(&self) -> &str {
            self.label.as_str()
        }

        pub fn tone(&self) -> &str {
            self.tone.as_str()
        }
    }

    #[derive(Clone, Debug)]
    pub enum VerdantRuntimeStatusSignal {
        openDockRequest(VerdantRuntimeStatusData0),
    }

    impl g::EventEmitter<VerdantRuntimeStatusSignal> for VerdantRuntimeStatus {}

    pub struct VerdantRuntimeStatus {
        props: VerdantRuntimeStatusProps,
        style_projection: Option<Box<dyn Fn(&VerdantRuntimeStatusProjection, &mut Sty)>>,
        publication: p::PublicationQueue<VerdantRuntimeStatusCommand>,
        resolve_token: Box<dyn Fn(&str, &mut Sty)>,
    }

    pub struct VerdantRuntimeStatusActions<'a, 'app> {
        owner: &'a mut VerdantRuntimeStatus,
        cx: &'a mut Cx<'app, VerdantRuntimeStatus>,
    }

    impl VerdantRuntimeStatusActions<'_, '_> {
        pub fn openDock(&mut self) -> ActionOutcome {
            p::dispatch_action(
                !self.owner.publication.publishing,
                self.owner,
                self.cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantRuntimeStatusCommand::Action6, __pui_c)
                },
                |_, _| {},
            )
        }
    }

    enum VerdantRuntimeStatusCommand {
        Props(VerdantRuntimeStatusProps),
        Action6,
    }

    impl VerdantRuntimeStatus {
        pub fn new(
            props: VerdantRuntimeStatusProps,
            resolve_token: impl Fn(&str, &mut Sty) + 'static,
        ) -> Self {
            Self {
                props,
                style_projection: None,
                publication: p::PublicationQueue::new(),
                resolve_token: Box::new(resolve_token),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&VerdantRuntimeStatusProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> VerdantRuntimeStatusProjection {
            VerdantRuntimeStatusProjection {
                label: String::from(self.props.label.as_str()),
                tone: String::from(self.props.tone.as_str()),
            }
        }

        pub fn set_props(
            &mut self,
            props: VerdantRuntimeStatusProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantRuntimeStatusCommand::Props(props), cx)
        }

        pub fn actions<'a, 'app>(
            &'a mut self,
            cx: &'a mut Cx<'app, Self>,
        ) -> VerdantRuntimeStatusActions<'a, 'app> {
            VerdantRuntimeStatusActions { owner: self, cx }
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantRuntimeStatusCommand,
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
            cmd: VerdantRuntimeStatusCommand,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            match cmd {
                VerdantRuntimeStatusCommand::Props(props) => {
                    let changed = self.props.label != props.label || self.props.tone != props.tone;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantRuntimeStatusCommand::Action6 => self.__pui_action_6(cx),
            }
        }

        fn __pui_action_6(&mut self, cx: &mut Cx<Self>) -> ActionOutcome {
            let local_1: VerdantRuntimeStatusData0 = VerdantRuntimeStatusData0 { open: true };
            p::begin_delivery(cx);
            cx.emit(VerdantRuntimeStatusSignal::openDockRequest(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_fn_0(arg_0: &str) -> g::ArcCow<'static, [Str]> {
            if arg_0 == "success" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("verdant-runtime-chip"),
                        Str::new_static("verdant-runtime-chip-success"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 == "warning" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("verdant-runtime-chip"),
                        Str::new_static("verdant-runtime-chip-warning"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 == "error" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("verdant-runtime-chip"),
                        Str::new_static("verdant-runtime-chip-error"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 == "info" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("verdant-runtime-chip"),
                        Str::new_static("verdant-runtime-chip-info"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            {
                static T: &[Str] = &[Str::new_static("verdant-runtime-chip")];
                g::ArcCow::Borrowed(T)
            }
        }

        fn __pui_fn_1(p1: &str) -> g::ArcCow<'static, [Str]> {
            Self::__pui_fn_0(p1)
        }

        fn __pui_fn_2(arg_0: &str) -> g::ArcCow<'static, [Str]> {
            if arg_0 == "success" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("verdant-runtime-dot"),
                        Str::new_static("verdant-runtime-dot-success"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 == "warning" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("verdant-runtime-dot"),
                        Str::new_static("verdant-runtime-dot-warning"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 == "error" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("verdant-runtime-dot"),
                        Str::new_static("verdant-runtime-dot-error"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            if arg_0 == "info" {
                return {
                    static T: &[Str] = &[
                        Str::new_static("verdant-runtime-dot"),
                        Str::new_static("verdant-runtime-dot-info"),
                    ];
                    g::ArcCow::Borrowed(T)
                };
            }
            {
                static T: &[Str] = &[Str::new_static("verdant-runtime-dot")];
                g::ArcCow::Borrowed(T)
            }
        }

        fn __pui_fn_3(p1: &str) -> g::ArcCow<'static, [Str]> {
            Self::__pui_fn_2(p1)
        }

        fn __pui_fn_7(p1: &str) -> g::ArcCow<'static, [Str]> {
            Self::__pui_fn_3(p1)
        }

        fn __pui_fn_9(p1: &str) -> g::ArcCow<'static, [Str]> {
            Self::__pui_fn_1(p1)
        }
    }

    impl g::Render for VerdantRuntimeStatus {
        fn render(&mut self, _window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let text_2 = Str::from(self.props.label.as_str());
            let mut node = g::div()
                .id(("VerdantRuntimeStatus", cx.entity_id()))
                .role(g::Role::Button);
            node = node.aria_label(text_2.clone());
            let tokens = Self::__pui_fn_9(self.props.tone.as_str());
            for t in tokens.iter() {
                (self.resolve_token)(t.as_str(), node.style());
            }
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
                        __pui_v.__pui_submit(VerdantRuntimeStatusCommand::Action6, __pui_c)
                    },
                    |_, _| {},
                );
            }));
            node = node.child({
                let mut node = g::div().flex().flex_row();
                let tokens = Self::__pui_fn_7(self.props.tone.as_str());
                for t in tokens.iter() {
                    (self.resolve_token)(t.as_str(), node.style());
                }
                node
            });
            node = node.child(text_2);
            node
        }
    }
}

pub use self::__pui_generated::*;
