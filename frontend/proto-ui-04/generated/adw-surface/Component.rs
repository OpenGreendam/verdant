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
                    (
                        __pui_cse_0 == "card",
                        &[
                            "w-full",
                            "bg-card",
                            "text-foreground",
                            "rounded-card",
                            "clip",
                        ],
                    ),
                    (
                        __pui_cse_0 == "well",
                        &["w-full", "bg-control", "rounded-control"],
                    ),
                    (
                        __pui_cse_0 == "badge",
                        &[
                            "px-badge",
                            "py-badge",
                            "bg-control",
                            "text-secondary",
                            "rounded-control-compact",
                            "text-label",
                        ],
                    ),
                    (
                        __pui_cse_0 == "linked",
                        &[
                            "flex",
                            "items-center",
                            "p-linked",
                            "bg-control",
                            "rounded-control",
                        ],
                    ),
                    (
                        __pui_cse_0 == "check",
                        &[
                            "flex",
                            "items-center",
                            "justify-center",
                            "size-check",
                            "bg-check",
                            "rounded-control-compact",
                        ],
                    ),
                    (
                        __pui_cse_0 == "radio",
                        &[
                            "flex",
                            "items-center",
                            "justify-center",
                            "size-check",
                            "bg-check",
                            "rounded-full",
                        ],
                    ),
                    (
                        __pui_cse_0 == "window",
                        &[
                            "size-full",
                            "bg-surface",
                            "text-foreground",
                            "rounded-dialog",
                            "shadow-window",
                        ],
                    ),
                    (
                        __pui_cse_0 == "window-full",
                        &["size-full", "bg-surface", "text-foreground"],
                    ),
                    (
                        __pui_cse_0 == "frame",
                        &["size-full", "bg-surface", "shadow-frame"],
                    ),
                    (__pui_cse_0 == "frame-edge", &["size-full", "edge-all"]),
                    (
                        __pui_cse_0 == "key-white",
                        &[
                            "size-full",
                            "bg-key-white",
                            "text-foreground",
                            "edge-key",
                            "rounded-key",
                            "text-label",
                        ],
                    ),
                    (
                        __pui_cse_0 == "key-black",
                        &[
                            "size-full",
                            "bg-key-black",
                            "text-secondary",
                            "edge-key",
                            "rounded-key",
                            "text-label",
                        ],
                    ),
                    (
                        __pui_cse_0 == "hint",
                        &[
                            "px-hint",
                            "py-hint",
                            "bg-hint",
                            "text-on-hint",
                            "rounded-control",
                            "text-body",
                        ],
                    ),
                    (
                        __pui_cse_0 == "pane",
                        &["size-full", "bg-surface", "text-foreground"],
                    ),
                    (
                        __pui_cse_0 == "bar",
                        &["size-full", "bg-surface", "edge-bottom"],
                    ),
                    (
                        __pui_cse_0 == "bar-end",
                        &["size-full", "bg-surface", "edge-top"],
                    ),
                    (
                        __pui_cse_0 == "header",
                        &["size-full", "bg-header", "edge-bottom"],
                    ),
                    (
                        __pui_cse_0 == "header-end",
                        &["size-full", "bg-header", "edge-top"],
                    ),
                    (
                        __pui_cse_0 == "lane",
                        &["size-full", "bg-surface", "edge-right", "text-label"],
                    ),
                    (
                        __pui_cse_0 == "lane-plot",
                        &["size-full", "bg-plot", "edge-bottom", "edge-right"],
                    ),
                    (
                        __pui_cse_0 == "corner",
                        &["size-full", "bg-surface", "edge-bottom", "edge-right"],
                    ),
                    (
                        __pui_cse_0 == "corner-end",
                        &["size-full", "bg-surface", "edge-top", "edge-right"],
                    ),
                    (
                        __pui_cse_0 == "banner",
                        &["w-full", "bg-control", "text-foreground", "text-body"],
                    ),
                    (
                        __pui_cse_0 == "pill",
                        &[
                            "px-pill",
                            "py-badge",
                            "bg-accent-soft",
                            "text-accent",
                            "rounded-full",
                            "text-label",
                        ],
                    ),
                    (
                        __pui_cse_0 == "popup",
                        &[
                            "w-full",
                            "bg-popover",
                            "text-foreground",
                            "edge-all",
                            "rounded-control",
                            "shadow-popover",
                        ],
                    ),
                    (
                        __pui_cse_0 == "entry",
                        &[
                            "size-full",
                            "bg-popover",
                            "text-foreground",
                            "edge-accent",
                            "rounded-control",
                            "shadow-popover",
                        ],
                    ),
                    (__pui_cse_0 == "line", &["w-full", "h-line", "bg-line"]),
                    (
                        __pui_cse_0 == "line-upright",
                        &["h-full", "w-line", "bg-line"],
                    ),
                    (
                        __pui_cse_0 == "graph",
                        &["size-full", "bg-view", "edge-all", "rounded-graph", "clip"],
                    ),
                    (__pui_cse_0 == "ring", &["size-full", "rounded-full"]),
                    (__pui_cse_0 == "tick", &["size-full", "bg-tick"]),
                    (__pui_cse_0 == "key-lit", &["size-full", "bg-key-lit"]),
                    (
                        __pui_cse_0 == "thumb",
                        &["size-full", "bg-thumb", "rounded-full"],
                    ),
                    (
                        __pui_cse_0 == "mark",
                        &["size-full", "bg-mark", "rounded-full"],
                    ),
                    (
                        __pui_cse_0 == "grip",
                        &["size-full", "bg-bar", "rounded-full"],
                    ),
                ],
                Some(self.resolve_token.as_ref()),
                node.style(),
            );
            if (__pui_cse_0 == "pane" || __pui_cse_0 == "lane") && self.props.current {
                (self.resolve_token)("bg-surface-selected", node.style());
            }
            if __pui_cse_0 == "entry" && self.props.invalid {
                (self.resolve_token)("edge-warning", node.style());
            }
            if __pui_cse_0 == "window" && self.props.current {
                (self.resolve_token)("shadow-window-front", node.style());
            }
            if (__pui_cse_0 == "check" || __pui_cse_0 == "radio") && self.props.current {
                (self.resolve_token)("bg-accent", node.style());
            }
            if (__pui_cse_0 == "key-white" || __pui_cse_0 == "key-black") && self.props.current {
                (self.resolve_token)("bg-accent", node.style());
            }
            if __pui_cse_0 == "badge" && self.props.invalid {
                p::style_tokens(
                    &["bg-error", "text-accent-foreground"],
                    Some(self.resolve_token.as_ref()),
                    node.style(),
                );
            }
            if __pui_cse_0 == "switch" && self.props.current {
                (self.resolve_token)("bg-accent", node.style());
            }
            if __pui_cse_0 == "ring" && self.props.current {
                (self.resolve_token)("edge-ring", node.style());
            }
            if __pui_cse_0 == "tick" && self.props.current {
                (self.resolve_token)("bg-tick-current", node.style());
            }
            if self.props.focused {
                (self.resolve_token)("ring-field", node.style());
            }
            if self.props.invalid && __pui_cse_0 != "badge" && __pui_cse_0 != "entry" {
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
