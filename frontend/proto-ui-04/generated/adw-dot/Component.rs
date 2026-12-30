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
    pub struct AdwDotProps {
        pub color: String,
        pub size: f64,
    }

    impl AdwDotProps {
        pub fn new() -> Self {
            Self {
                color: String::from("currentColor"),
                size: 10.0,
            }
        }
    }

    impl Default for AdwDotProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct AdwDotProjection {}

    impl AdwDotProjection {}

    pub struct AdwDot {
        props: AdwDotProps,
        style_projection: Option<Box<dyn Fn(&AdwDotProjection, &mut Sty)>>,
        resolve_token: Box<dyn Fn(&str, &mut Sty)>,
    }

    impl AdwDot {
        pub fn new(props: AdwDotProps, resolve_token: impl Fn(&str, &mut Sty) + 'static) -> Self {
            Self {
                props,
                style_projection: None,
                resolve_token: Box::new(resolve_token),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&AdwDotProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> AdwDotProjection {
            AdwDotProjection {}
        }

        pub fn set_props(&mut self, props: AdwDotProps, cx: &mut Cx<Self>) {
            self.props = props;
        }
    }

    impl g::Render for AdwDot {
        fn render(&mut self, _window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let mut node = g::div();
            p::style_tokens(
                &["flex", "items-center", "justify-center"],
                Some(self.resolve_token.as_ref()),
                node.style(),
            );
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.child({
                let mut node = g::div();
                node = node.child(
                    p::SvgBuilder::new("svg")
                        .attr("viewBox", "0 0 10 10")
                        .attr("width", self.props.size)
                        .attr("height", self.props.size)
                        .child(
                            p::SvgBuilder::new("circle")
                                .attr("cx", 5.0)
                                .attr("cy", 5.0)
                                .attr("r", 5.0)
                                .attr("fill", self.props.color.as_str()),
                        )
                        .build(),
                );
                node
            });
            node
        }
    }
}

pub use self::__pui_generated::*;
