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
    pub struct AdwIndicatorProps {
        pub index: f64,
        pub vertical: bool,
    }

    impl AdwIndicatorProps {
        pub fn new() -> Self {
            Self {
                index: 0.0,
                vertical: false,
            }
        }
    }

    impl Default for AdwIndicatorProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct AdwIndicatorProjection {}

    impl AdwIndicatorProjection {}

    pub struct AdwIndicator {
        props: AdwIndicatorProps,
        style_projection: Option<Box<dyn Fn(&AdwIndicatorProjection, &mut Sty)>>,
        resolve_token: Box<dyn Fn(&str, &mut Sty)>,
    }

    impl AdwIndicator {
        pub fn new(
            props: AdwIndicatorProps,
            resolve_token: impl Fn(&str, &mut Sty) + 'static,
        ) -> Self {
            Self {
                props,
                style_projection: None,
                resolve_token: Box::new(resolve_token),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&AdwIndicatorProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> AdwIndicatorProjection {
            AdwIndicatorProjection {}
        }

        pub fn set_props(&mut self, props: AdwIndicatorProps, cx: &mut Cx<Self>) {
            let changed =
                p::diff_f64(self.props.index, props.index) || self.props.vertical != props.vertical;
            self.props = props;
            if changed {
                cx.notify();
            }
        }
    }

    impl g::Render for AdwIndicator {
        fn render(&mut self, window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let __pui_motion = p::view_motion::view_motion(
                cx.entity_id(),
                p::view_motion::MotionTarget {
                    response: 0.34,
                    damping: 0.78,
                    offset: [0.0, 0.0],
                    slide: [
                        if self.props.vertical {
                            0.0
                        } else {
                            self.props.index
                        },
                        if self.props.vertical {
                            self.props.index
                        } else {
                            0.0
                        },
                    ],
                    follow: [0.0, 0.0],
                    opacity: 1.0,
                },
                window,
                cx,
            );
            let mut node = g::div();
            p::style_tokens(
                &["size-full", "px-indicator"],
                Some(self.resolve_token.as_ref()),
                node.style(),
            );
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.child({
                let mut node = g::div();
                p::style_tokens(
                    &["size-full", "bg-flat-selected", "rounded-control"],
                    Some(self.resolve_token.as_ref()),
                    node.style(),
                );
                node
            });
            __pui_motion.place(node)
        }
    }
}

pub use self::__pui_generated::*;
