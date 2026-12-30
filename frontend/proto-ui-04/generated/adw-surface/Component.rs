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
    pub struct AdwSurfaceProps {
        pub variant: String,
        pub focused: bool,
        pub invalid: bool,
        pub current: bool,
        pub disabled: bool,
    }

    impl AdwSurfaceProps {
        pub fn new() -> Self {
            Self {
                variant: String::from("dialog"),
                focused: false,
                invalid: false,
                current: false,
                disabled: false,
            }
        }
    }

    impl Default for AdwSurfaceProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct AdwSurfaceProjection {}

    impl AdwSurfaceProjection {}

    pub struct AdwSurface {
        props: AdwSurfaceProps,
        style_projection: Option<Box<dyn Fn(&AdwSurfaceProjection, &mut Sty)>>,
        content: Option<Box<dyn Fn(&mut g::Window, &mut g::App) -> g::AnyElement>>,
        resolve_token: Box<dyn Fn(&str, &mut Sty)>,
    }

    impl AdwSurface {
        pub fn new(
            props: AdwSurfaceProps,
            resolve_token: impl Fn(&str, &mut Sty) + 'static,
        ) -> Self {
            Self {
                props,
                style_projection: None,
                content: None,
                resolve_token: Box::new(resolve_token),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&AdwSurfaceProjection, &mut Sty) + 'static,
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

        pub fn projection(&self) -> AdwSurfaceProjection {
            AdwSurfaceProjection {}
        }

        pub fn set_props(&mut self, props: AdwSurfaceProps, cx: &mut Cx<Self>) {
            let changed = self.props.variant != props.variant
                || self.props.focused != props.focused
                || self.props.invalid != props.invalid
                || self.props.current != props.current
                || self.props.disabled != props.disabled;
            self.props = props;
            if changed {
                cx.notify();
            }
        }
    }

    impl g::Render for AdwSurface {
        fn render(&mut self, window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let mut node = g::div();
            let __pui_cse_0 = self.props.variant.as_str();
            p::style_rules(
                &[
                    (
                        __pui_cse_0 == "scrim",
                        &[
                            "size-full",
                            "flex",
                            "items-center",
                            "justify-center",
                            "bg-scrim",
                        ],
                    ),
                    (
                        __pui_cse_0 == "dialog",
                        &[
                            "w-full",
                            "bg-popover",
                            "text-foreground",
                            "rounded-dialog",
                            "shadow-dialog",
                        ],
                    ),
                    (
                        __pui_cse_0 == "alert",
                        &[
                            "w-full",
                            "bg-popover",
                            "text-foreground",
                            "rounded-dialog",
                            "shadow-dialog",
                            "p-alert",
                        ],
                    ),
                    (
                        __pui_cse_0 == "field",
                        &[
                            "w-full",
                            "h-control",
                            "px-field",
                            "bg-field",
                            "text-foreground",
                            "rounded-control",
                            "text-body",
                        ],
                    ),
                    (
                        __pui_cse_0 == "toast",
                        &[
                            "bg-toast",
                            "text-on-toast",
                            "rounded-toast",
                            "shadow-dialog",
                            "px-toast",
                            "py-toast",
                            "text-body",
                        ],
                    ),
                    (
                        __pui_cse_0 == "menu",
                        &[
                            "size-full",
                            "bg-popover",
                            "text-foreground",
                            "rounded-dialog",
                            "shadow-popover",
                            "text-body",
                        ],
                    ),
                    (
                        __pui_cse_0 == "menu-item",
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
                        __pui_cse_0 == "spin",
                        &[
                            "flex",
                            "items-center",
                            "w-full",
                            "h-control",
                            "bg-control",
                            "rounded-control",
                            "text-body",
                        ],
                    ),
                    (
                        __pui_cse_0 == "spin-compact",
                        &[
                            "flex",
                            "items-center",
                            "w-full",
                            "h-control-compact",
                            "bg-control",
                            "rounded-control-compact",
                            "text-body",
                        ],
                    ),
                    (
                        __pui_cse_0 == "spin-plain",
                        &[
                            "flex",
                            "items-center",
                            "w-full",
                            "h-control",
                            "rounded-control",
                            "text-body",
                        ],
                    ),
                    (
                        __pui_cse_0 == "switch",
                        &[
                            "w-switch",
                            "h-switch",
                            "p-switch",
                            "rounded-switch",
                            "bg-switch",
                        ],
                    ),
                ],
                Some(self.resolve_token.as_ref()),
                node.style(),
            );
            if __pui_cse_0 == "menu-item" && self.props.current {
                (self.resolve_token)("bg-flat-hover", node.style());
            }
            if __pui_cse_0 == "switch" && self.props.current {
                (self.resolve_token)("bg-accent", node.style());
            }
            if self.props.focused {
                (self.resolve_token)("ring-field", node.style());
            }
            if self.props.invalid {
                (self.resolve_token)("ring-invalid", node.style());
            }
            if self.props.disabled {
                (self.resolve_token)("opacity-50", node.style());
            }
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.children(self.content.as_ref().map(|content| content(window, cx)));
            node
        }
    }
}

pub use self::__pui_generated::*;
