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
    use ::proto_ui_gpui_support as p;

    type Cx<'a, T> = g::Context<'a, T>;
    type Str = g::SharedString;
    type Sty = g::StyleRefinement;

    #[derive(Clone, Debug)]
    pub struct AdwSheetProps {
        pub kind: String,
        pub open: bool,
        pub drag: f64,
        pub held: bool,
        pub from: f64,
        pub vertical: bool,
    }

    impl AdwSheetProps {
        pub fn new() -> Self {
            Self {
                kind: String::from("bottom"),
                open: false,
                drag: 0.0,
                held: false,
                from: 0.0,
                vertical: false,
            }
        }
    }

    impl Default for AdwSheetProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct AdwSheetProjection {}

    impl AdwSheetProjection {}

    pub struct AdwSheet {
        props: AdwSheetProps,
        style_projection: Option<Box<dyn Fn(&AdwSheetProjection, &mut Sty)>>,
        content: Option<Box<dyn Fn(&mut g::Window, &mut g::App) -> g::AnyElement>>,
        resolve_token: Box<dyn Fn(&str, &mut Sty)>,
    }

    impl AdwSheet {
        pub fn new(props: AdwSheetProps, resolve_token: impl Fn(&str, &mut Sty) + 'static) -> Self {
            Self {
                props,
                style_projection: None,
                content: None,
                resolve_token: Box::new(resolve_token),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&AdwSheetProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn with_content(
            mut self,
            c: impl Fn(&mut g::Window, &mut g::App) -> g::AnyElement + 'static,
        ) -> Self {
            self.content = Some(Box::new(c));
            self
        }

        pub fn projection(&self) -> AdwSheetProjection {
            AdwSheetProjection {}
        }

        pub fn set_props(&mut self, props: AdwSheetProps, cx: &mut Cx<Self>) {
            let changed = self.props.kind != props.kind
                || self.props.open != props.open
                || p::diff_f64(self.props.drag, props.drag)
                || self.props.held != props.held
                || p::diff_f64(self.props.from, props.from)
                || self.props.vertical != props.vertical;
            self.props = props;
            if changed {
                cx.notify();
            }
        }

        fn __pui_fn_0(p1: bool) -> f64 {
            if p1 {
                0.0
            } else {
                1.0
            }
        }

        fn __pui_fn_1(p0: &str) -> bool {
            p0 == "side"
        }

        fn __pui_fn_2(p0: &str) -> bool {
            p0 == "bottom" || p0 == "tray"
        }

        fn __pui_fn_3(p0: &str, p4: f64, p1: bool) -> f64 {
            if p0 == "page" {
                Self::__pui_fn_0(p1) * p4 * 36.0
            } else {
                0.0
            }
        }

        fn __pui_fn_4(p3: bool) -> f64 {
            if p3 {
                1.0
            } else {
                0.0
            }
        }
    }

    impl g::Render for AdwSheet {
        fn render(&mut self, window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let __pui_motion = p::view_motion::view_motion(
                cx.entity_id(),
                p::view_motion::MotionTarget {
                    response: if self.props.kind.as_str() == "page" {
                        0.3
                    } else {
                        0.38
                    },
                    damping: if self.props.kind.as_str() == "page"
                        || self.props.kind.as_str() == "scrim"
                    {
                        1.0
                    } else {
                        0.86
                    },
                    offset: [
                        if Self::__pui_fn_1(self.props.kind.as_str()) {
                            self.props.drag
                        } else {
                            if self.props.vertical {
                                0.0
                            } else {
                                Self::__pui_fn_3(
                                    self.props.kind.as_str(),
                                    self.props.from,
                                    self.props.open,
                                )
                            }
                        },
                        if Self::__pui_fn_2(self.props.kind.as_str()) {
                            self.props.drag
                        } else {
                            if self.props.vertical {
                                Self::__pui_fn_3(
                                    self.props.kind.as_str(),
                                    self.props.from,
                                    self.props.open,
                                )
                            } else {
                                0.0
                            }
                        },
                    ],
                    slide: [
                        if Self::__pui_fn_1(self.props.kind.as_str()) {
                            Self::__pui_fn_0(self.props.open)
                        } else {
                            0.0
                        },
                        if Self::__pui_fn_2(self.props.kind.as_str()) {
                            Self::__pui_fn_0(self.props.open)
                        } else {
                            0.0
                        },
                    ],
                    follow: [
                        Self::__pui_fn_4(self.props.held),
                        Self::__pui_fn_4(self.props.held),
                    ],
                    opacity: if self.props.open
                        || Self::__pui_fn_1(self.props.kind.as_str())
                        || Self::__pui_fn_2(self.props.kind.as_str())
                    {
                        1.0
                    } else {
                        0.0
                    },
                },
                window,
                cx,
            );
            let __pui_present = p::view_presence::view_presence(
                cx.weak_entity(),
                self.props.open,
                p::view_presence::Until::Rest(__pui_motion.moving()),
                p::view_presence::Interrupt::Reverse,
                None,
                window,
                cx,
            );
            let mut node = g::div();
            let __pui_cse_0 = self.props.kind.as_str();
            p::style_rules(
                &[
                    (
                        __pui_cse_0 == "bottom",
                        &[
                            "size-full",
                            "bg-surface",
                            "text-foreground",
                            "rounded-sheet",
                        ],
                    ),
                    (
                        __pui_cse_0 == "side",
                        &["size-full", "bg-surface", "text-foreground", "edge-left"],
                    ),
                    (
                        __pui_cse_0 == "tray",
                        &[
                            "size-full",
                            "bg-surface",
                            "text-foreground",
                            "rounded-sheet",
                        ],
                    ),
                ],
                Some(self.resolve_token.as_ref()),
                node.style(),
            );
            if self.props.open && (Self::__pui_fn_1(__pui_cse_0) || Self::__pui_fn_2(__pui_cse_0)) {
                (self.resolve_token)("shadow-dialog", node.style());
            }
            if __pui_cse_0 == "scrim" {
                p::style_tokens(
                    &["size-full", "bg-scrim"],
                    Some(self.resolve_token.as_ref()),
                    node.style(),
                );
            }
            if __pui_cse_0 == "page" {
                (self.resolve_token)("size-full", node.style());
            }
            __pui_motion.fade(node.style());
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            if __pui_present {
                node = node.children(self.content.as_ref().map(|content| content(window, cx)));
            }
            __pui_motion.place(node)
        }
    }
}

pub use self::__pui_generated::*;
