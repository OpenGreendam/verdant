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
    pub struct VerdantScrollBothProps {
        pub label: String,
    }

    impl VerdantScrollBothProps {
        pub fn new() -> Self {
            Self {
                label: String::from(""),
            }
        }
    }

    impl Default for VerdantScrollBothProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantScrollBothProjection {}

    impl VerdantScrollBothProjection {}

    pub struct VerdantScrollBoth {
        props: VerdantScrollBothProps,
        style_projection: Option<Box<dyn Fn(&VerdantScrollBothProjection, &mut Sty)>>,
        content: Option<Box<dyn Fn(&mut g::Window, &mut g::App) -> g::AnyElement>>,
        field_0: String,
        field_1: String,
        field_2: bool,
        field_3: f64,
        field_4: f64,
        field_5: bool,
        field_6: bool,
        field_7: f64,
        field_8: f64,
        field_9: bool,
        field_10: bool,
        field_11: bool,
        field_12: bool,
        focus_handle: g::FocusHandle,
        focus_events: p::FocusEvents,
        scroll: p::scroll::ProtoScroll,
        resolve_token: Box<dyn Fn(&str, &mut Sty)>,
    }

    impl VerdantScrollBoth {
        pub fn new(
            props: VerdantScrollBothProps,
            resolve_token: impl Fn(&str, &mut Sty) + 'static,
            cx: &mut Cx<Self>,
        ) -> Self {
            let field_0 = String::from("both");
            let field_1 = String::from("unresolved");
            let field_2 = false;
            let field_3 = 0.0;
            let field_4 = 1.0;
            let field_5 = false;
            let field_6 = false;
            let field_7 = 0.0;
            let field_8 = 1.0;
            let field_9 = false;
            let field_10 = false;
            let field_11 = false;
            let field_12 = false;
            let scroll = p::scroll::ProtoScroll::new(p::scroll::ScrollAxis::Both);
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
                field_2,
                field_3,
                field_4,
                field_5,
                field_6,
                field_7,
                field_8,
                field_9,
                field_10,
                field_11,
                field_12,
                focus_handle: cx.focus_handle().tab_stop(true),
                focus_events: p::FocusEvents::default(),
                scroll,
                resolve_token: Box::new(resolve_token),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&VerdantScrollBothProjection, &mut Sty) + 'static,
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

        pub fn projection(&self) -> VerdantScrollBothProjection {
            VerdantScrollBothProjection {}
        }

        pub fn set_props(
            &mut self,
            props: VerdantScrollBothProps,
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

        fn __pui_action_15(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: String,
            arg_1: String,
            arg_2: bool,
            arg_3: f64,
            arg_4: f64,
            arg_5: bool,
            arg_6: bool,
            arg_7: f64,
            arg_8: f64,
            arg_9: bool,
            arg_10: bool,
        ) -> ActionOutcome {
            self.field_0 = arg_0;
            self.field_1 = arg_1;
            self.field_2 = arg_2;
            self.field_3 = arg_3;
            self.field_4 = arg_4;
            self.field_5 = arg_5;
            self.field_6 = arg_6;
            self.field_7 = arg_7;
            self.field_8 = arg_8;
            self.field_9 = arg_9;
            self.field_10 = arg_10;
            ActionOutcome::Committed
        }

        fn __pui_action_18(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: bool,
            arg_1: bool,
        ) -> ActionOutcome {
            self.field_11 = arg_0;
            self.field_12 = arg_1;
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

        fn __pui_scroll_sample(&mut self, cx: &mut Cx<Self>, facts: p::scroll::SurfaceFacts) {
            p::dispatch_action(
                true,
                self,
                cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_action_15(
                        __pui_c,
                        String::from("both"),
                        String::from("system"),
                        facts.scrolling,
                        facts.horizontal.position,
                        facts.horizontal.visible_ratio,
                        facts.horizontal.can_scroll_before,
                        facts.horizontal.can_scroll_after,
                        facts.vertical.position,
                        facts.vertical.visible_ratio,
                        facts.vertical.can_scroll_before,
                        facts.vertical.can_scroll_after,
                    )
                },
                |_, _| {},
            );
        }

        fn __pui_focus_changed(&mut self, focused: bool, visible: bool, cx: &mut Cx<Self>) {
            p::dispatch_action(
                true,
                self,
                cx,
                move |__pui_v, __pui_c| __pui_v.__pui_action_18(__pui_c, focused, visible),
                |_, _| {},
            );
        }
    }

    impl g::Render for VerdantScrollBoth {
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
                .id(("VerdantScrollBoth", cx.entity_id()))
                .role(g::Role::Group)
                .overflow_scroll()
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
            p::scroll::view_scroll_surface(
                node,
                self.scroll.handle(),
                cx.weak_entity(),
                cx.entity_id(),
                Some(Self::__pui_scroll_sample),
            )
        }
    }
}

pub use self::__pui_generated::*;
