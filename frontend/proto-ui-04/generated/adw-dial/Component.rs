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
    pub struct AdwDialProps {
        pub trough: String,
        pub fill: String,
        pub turn: String,
        pub size: f64,
        pub focused: bool,
    }

    impl AdwDialProps {
        pub fn new() -> Self {
            Self {
                trough: String::from(""),
                fill: String::from(""),
                turn: String::from(""),
                size: 64.0,
                focused: false,
            }
        }
    }

    impl Default for AdwDialProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct AdwDialProjection {}

    impl AdwDialProjection {}

    pub struct AdwDial {
        props: AdwDialProps,
        style_projection: Option<Box<dyn Fn(&AdwDialProjection, &mut Sty)>>,
        resolve_token: Box<dyn Fn(&str, &mut Sty)>,
    }

    impl AdwDial {
        pub fn new(props: AdwDialProps, resolve_token: impl Fn(&str, &mut Sty) + 'static) -> Self {
            Self {
                props,
                style_projection: None,
                resolve_token: Box::new(resolve_token),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&AdwDialProjection, &mut Sty) + 'static,
        ) -> Self {
            self.style_projection = Some(Box::new(s));
            self
        }

        pub fn projection(&self) -> AdwDialProjection {
            AdwDialProjection {}
        }

        pub fn set_props(&mut self, props: AdwDialProps, cx: &mut Cx<Self>) {
            let changed = self.props.focused != props.focused;
            self.props = props;
            if changed {
                cx.notify();
            }
        }
    }

    impl g::Render for AdwDial {
        fn render(&mut self, _window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let mut node = g::div();
            p::style_tokens(
                &["relative", "size-full", "cursor-ns-resize"],
                Some(self.resolve_token.as_ref()),
                node.style(),
            );
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.child({
                let mut node = g::div();
                p::style_tokens(
                    &["absolute", "scale-all", "text-trough"],
                    Some(self.resolve_token.as_ref()),
                    node.style(),
                );
                node = node.child({
                    let mut node = g::div();
                    node = node.child(
                        p::SvgBuilder::new("svg")
                            .attr("viewBox", "0 0 64 64")
                            .attr("width", self.props.size)
                            .attr("height", self.props.size)
                            .child(
                                p::SvgBuilder::new("path")
                                    .attr("d", self.props.trough.as_str())
                                    .attr("fill", "none")
                                    .attr("stroke", "currentColor")
                                    .attr("stroke-width", 3.5)
                                    .attr("stroke-linecap", "round"),
                            )
                            .build(),
                    );
                    node
                });
                node
            });
            node = node.child({
                let mut node = g::div();
                p::style_tokens(
                    &["absolute", "scale-all", "text-accent"],
                    Some(self.resolve_token.as_ref()),
                    node.style(),
                );
                node = node.child({
                    let mut node = g::div();
                    node = node.child(
                        p::SvgBuilder::new("svg")
                            .attr("viewBox", "0 0 64 64")
                            .attr("width", self.props.size)
                            .attr("height", self.props.size)
                            .child(
                                p::SvgBuilder::new("path")
                                    .attr("d", self.props.fill.as_str())
                                    .attr("fill", "none")
                                    .attr("stroke", "currentColor")
                                    .attr("stroke-width", 3.5)
                                    .attr("stroke-linecap", "round"),
                            )
                            .build(),
                    );
                    node
                });
                node
            });
            node = node.child({
                let mut node = g::div();
                p::style_tokens(
                    &["absolute", "scale-all", "text-knob"],
                    Some(self.resolve_token.as_ref()),
                    node.style(),
                );
                node = node.child({
                    let mut node = g::div();
                    node = node.child(
                        p::SvgBuilder::new("svg")
                            .attr("viewBox", "0 0 64 64")
                            .attr("width", self.props.size)
                            .attr("height", self.props.size)
                            .child(
                                p::SvgBuilder::new("circle")
                                    .attr("cx", 32.0)
                                    .attr("cy", 32.0)
                                    .attr("r", 22.0)
                                    .attr("fill", "currentColor"),
                            )
                            .build(),
                    );
                    node
                });
                node
            });
            node = node.child({
                let mut node = g::div();
                let tokens = if self.props.focused {
                    {
                        static T: &[Str] = &[
                            Str::new_static("absolute"),
                            Str::new_static("scale-all"),
                            Str::new_static("text-accent"),
                        ];
                        g::ArcCow::Borrowed(T)
                    }
                } else {
                    {
                        static T: &[Str] = &[Str::new_static("hidden")];
                        g::ArcCow::Borrowed(T)
                    }
                };
                for t in tokens.iter() {
                    (self.resolve_token)(t.as_str(), node.style());
                }
                node = node.child({
                    let mut node = g::div();
                    node = node.child(
                        p::SvgBuilder::new("svg")
                            .attr("viewBox", "0 0 64 64")
                            .attr("width", self.props.size)
                            .attr("height", self.props.size)
                            .child(
                                p::SvgBuilder::new("circle")
                                    .attr("cx", 32.0)
                                    .attr("cy", 32.0)
                                    .attr("r", 21.0)
                                    .attr("fill", "none")
                                    .attr("stroke", "currentColor")
                                    .attr("stroke-width", 2.0),
                            )
                            .build(),
                    );
                    node
                });
                node
            });
            node = node.child({
                let mut node = g::div();
                p::style_tokens(
                    &["absolute", "scale-all", "text-foreground"],
                    Some(self.resolve_token.as_ref()),
                    node.style(),
                );
                node = node.child({
                    let mut node = g::div();
                    node = node.child(
                        p::SvgBuilder::new("svg")
                            .attr("viewBox", "0 0 64 64")
                            .attr("width", self.props.size)
                            .attr("height", self.props.size)
                            .child(
                                p::SvgBuilder::new("circle")
                                    .attr("cx", 49.5)
                                    .attr("cy", 32.0)
                                    .attr("r", 2.5)
                                    .attr("fill", "currentColor")
                                    .attr("transform", self.props.turn.as_str()),
                            )
                            .build(),
                    );
                    node
                });
                node
            });
            node
        }
    }
}

pub use self::__pui_generated::*;
