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

    #[derive(Clone, Debug)]
    pub struct VerdantScrollHorizontalProps {
        pub label: String,
    }

    impl VerdantScrollHorizontalProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
            }
        }
    }

    impl Default for VerdantScrollHorizontalProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantScrollHorizontalProjection {}

    impl VerdantScrollHorizontalProjection {}

    pub struct VerdantScrollHorizontal {
        props: VerdantScrollHorizontalProps,
        style_projection: Option<Box<dyn Fn(&VerdantScrollHorizontalProjection, &mut Sty)>>,
        content: Option<Box<dyn Fn(&mut g::Window, &mut g::App) -> g::AnyElement>>,
        field_0: bool,
        field_1: bool,
        focus_handle: g::FocusHandle,
        focus_events: p::FocusEvents,
        scroll: p::scroll::ProtoScroll,
        resolve_token: Box<dyn Fn(&str, &mut Sty)>,
    }

    impl VerdantScrollHorizontal {
        pub fn new(
            props: VerdantScrollHorizontalProps,
            resolve_token: impl Fn(&str, &mut Sty) + 'static,
            cx: &mut Cx<Self>,
        ) -> Self {
            let field_0 = false;
            let field_1 = false;
            let scroll = p::scroll::ProtoScroll::new(p::scroll::ScrollAxis::Horizontal);
            scroll.publish(p::scroll::ScrollConfig {
                preserve_anchor: false,
                position: None,
            });
            Self {
                props,
                style_projection: None,
                content: None,
                field_0,
                field_1,
                focus_handle: cx.focus_handle().tab_stop(true),
                focus_events: p::FocusEvents::default(),
                scroll,
                resolve_token: Box::new(resolve_token),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&VerdantScrollHorizontalProjection, &mut Sty) + 'static,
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

        pub fn projection(&self) -> VerdantScrollHorizontalProjection {
            VerdantScrollHorizontalProjection {}
        }

        pub fn set_props(
            &mut self,
            props: VerdantScrollHorizontalProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            let changed = self.props.label != props.label;
            self.props = props;
            if changed {
                self.__pui_publish_scroll();
                cx.notify();
            }
            ActionOutcome::Committed
        }

        fn __pui_action_6(&mut self, cx: &mut Cx<Self>, arg_0: bool, arg_1: bool) -> ActionOutcome {
            self.field_0 = arg_0;
            self.field_1 = arg_1;
            ActionOutcome::Committed
        }

        fn __pui_publish_scroll(&self) {
            self.scroll.publish(p::scroll::ScrollConfig {
                preserve_anchor: false,
                position: None,
            });
        }

        pub fn scroll_handle(&self) -> g::ScrollHandle {
            self.scroll.gpui_handle()
        }

        fn __pui_focus_changed(&mut self, focused: bool, visible: bool, cx: &mut Cx<Self>) {
            p::dispatch_action(
                true,
                self,
                cx,
                move |__pui_v, __pui_c| __pui_v.__pui_action_6(__pui_c, focused, visible),
                |_, _| {},
            );
        }
    }

    impl g::Render for VerdantScrollHorizontal {
        fn render(&mut self, window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            if false && self.focus_handle.is_focused(window) {
                window.blur(cx);
            }
            self.focus_events
                .watch(&self.focus_handle, window, cx, Self::__pui_focus_changed);
            self.__pui_publish_scroll();
            let mut node = g::div()
                .id(("VerdantScrollHorizontal", cx.entity_id()))
                .role(g::Role::Group)
                .overflow_x_scroll()
                .track_scroll(&self.scroll.gpui_handle());
            node = node.aria_label(Str::from(self.props.label.as_str()));
            (self.resolve_token)("relative", node.style());
            if true {
                node = node.track_focus(&self.focus_handle.clone().tab_stop(false));
            }
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.on_key_down(self.scroll.keys(cx.entity_id()));
            node = node.children(self.content.as_ref().map(|content| content(window, cx)));
            p::scroll::view_scroll(
                node,
                self.scroll.handle(),
                cx.weak_entity(),
                cx.entity_id(),
                None,
            )
        }
    }
}

pub use self::__pui_generated::*;
