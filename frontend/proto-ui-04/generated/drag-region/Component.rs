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
    pub struct VerdantDragRegionData0 {
        pub altKey: bool,
        pub ctrlKey: bool,
        pub distanceX: f64,
        pub distanceY: f64,
        pub metaKey: bool,
        pub phase: String,
        pub pointerType: String,
        pub pressCount: f64,
        pub reason: String,
        pub shiftKey: bool,
        pub velocityY: f64,
        pub x: f64,
        pub y: f64,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct VerdantDragRegionData1 {
        pub altKey: bool,
        pub ctrlKey: bool,
        pub deltaX: f64,
        pub deltaY: f64,
        pub distanceX: f64,
        pub distanceY: f64,
        pub generation: f64,
        pub layoutProgress: f64,
        pub metaKey: bool,
        pub phase: String,
        pub pointerType: String,
        pub pressCount: f64,
        pub ratioX: f64,
        pub ratioY: f64,
        pub reason: String,
        pub revision: f64,
        pub shiftKey: bool,
        pub totalX: f64,
        pub totalY: f64,
        pub velocityX: f64,
        pub velocityY: f64,
        pub x: f64,
        pub y: f64,
    }

    #[derive(Clone, Debug)]
    pub struct VerdantDragRegionProps {
        pub disabled: bool,
    }

    impl VerdantDragRegionProps {
        pub fn new() -> Self {
            Self { disabled: false }
        }
    }

    impl Default for VerdantDragRegionProps {
        fn default() -> Self {
            Self::new()
        }
    }

    #[derive(Clone, Debug)]
    pub struct VerdantDragRegionProjection {}

    impl VerdantDragRegionProjection {}

    #[derive(Clone, Debug)]
    pub enum VerdantDragRegionSignal {
        sampled(VerdantDragRegionData0),
    }

    impl g::EventEmitter<VerdantDragRegionSignal> for VerdantDragRegion {}

    pub struct VerdantDragRegion {
        props: VerdantDragRegionProps,
        style_projection: Option<Box<dyn Fn(&VerdantDragRegionProjection, &mut Sty)>>,
        content: Option<Box<dyn Fn(&mut g::Window, &mut g::App) -> g::AnyElement>>,
        publication: p::PublicationQueue<VerdantDragRegionCommand>,
        view_axis: p::view_axis::ViewAxis,
        resolve_token: Box<dyn Fn(&str, &mut Sty)>,
    }

    enum VerdantDragRegionCommand {
        Props(VerdantDragRegionProps),
        Action0(VerdantDragRegionData1),
    }

    impl VerdantDragRegion {
        pub fn new(
            props: VerdantDragRegionProps,
            resolve_token: impl Fn(&str, &mut Sty) + 'static,
        ) -> Self {
            let view_axis = p::view_axis::ViewAxis::new(
                p::view_axis::AxisMode::Both,
                p::view_axis::AxisActivation::Immediate,
                p::view_axis::AxisContactBasis::PreserveStart,
            );
            view_axis.publish(p::view_axis::AxisOptions {
                reverse: false,
                disabled: props.disabled,
                read_only: false,
                direction_rtl: false,
                vertical: None,
                contact_basis: None,
                epoch: None,
            });
            Self {
                props,
                style_projection: None,
                content: None,
                publication: p::PublicationQueue::new(),
                view_axis,
                resolve_token: Box::new(resolve_token),
            }
        }

        pub fn with_style_projection(
            mut self,
            s: impl Fn(&VerdantDragRegionProjection, &mut Sty) + 'static,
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

        pub fn projection(&self) -> VerdantDragRegionProjection {
            VerdantDragRegionProjection {}
        }

        pub fn set_props(
            &mut self,
            props: VerdantDragRegionProps,
            cx: &mut Cx<Self>,
        ) -> ActionOutcome {
            self.__pui_submit(VerdantDragRegionCommand::Props(props), cx)
        }

        fn __pui_submit(
            &mut self,
            cmd: VerdantDragRegionCommand,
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

        fn __pui_run(&mut self, cmd: VerdantDragRegionCommand, cx: &mut Cx<Self>) -> ActionOutcome {
            match cmd {
                VerdantDragRegionCommand::Props(props) => {
                    let changed = self.props.disabled != props.disabled;
                    self.props = props;
                    if changed {
                        p::begin_delivery(cx);
                        self.__pui_publish_axis();
                        cx.notify();
                        self.publication.mark(cx, true, Self::__pui_resume);
                    }
                    ActionOutcome::Committed
                }
                VerdantDragRegionCommand::Action0(arg_0) => self.__pui_action_0(cx, arg_0),
            }
        }

        fn __pui_action_0(
            &mut self,
            cx: &mut Cx<Self>,
            arg_0: VerdantDragRegionData1,
        ) -> ActionOutcome {
            let local_1: VerdantDragRegionData0 = VerdantDragRegionData0 {
                phase: String::from(arg_0.phase.as_str()),
                reason: String::from(arg_0.reason.as_str()),
                pointerType: String::from(arg_0.pointerType.as_str()),
                pressCount: arg_0.pressCount,
                x: arg_0.x,
                y: arg_0.y,
                distanceX: arg_0.distanceX,
                distanceY: arg_0.distanceY,
                velocityY: arg_0.velocityY,
                altKey: arg_0.altKey,
                ctrlKey: arg_0.ctrlKey,
                metaKey: arg_0.metaKey,
                shiftKey: arg_0.shiftKey,
            };
            p::begin_delivery(cx);
            cx.emit(VerdantDragRegionSignal::sampled(local_1));
            self.publication.mark(cx, true, Self::__pui_resume);
            ActionOutcome::Committed
        }

        fn __pui_publish_axis(&self) {
            self.view_axis.publish(p::view_axis::AxisOptions {
                reverse: false,
                disabled: self.props.disabled,
                read_only: false,
                direction_rtl: false,
                vertical: None,
                contact_basis: None,
                epoch: None,
            });
        }

        fn __pui_axis_sample(&mut self, cx: &mut Cx<Self>, sample: p::view_axis::AxisSample) {
            let sample = VerdantDragRegionData1 {
                altKey: sample.alt_key,
                ctrlKey: sample.ctrl_key,
                deltaX: sample.delta_x,
                deltaY: sample.delta_y,
                distanceX: sample.distance_x,
                distanceY: sample.distance_y,
                generation: sample.generation,
                layoutProgress: sample.layout_progress,
                metaKey: sample.meta_key,
                phase: String::from(sample.phase),
                pointerType: String::from(sample.pointer_type),
                pressCount: sample.press_count,
                ratioX: sample.ratio_x,
                ratioY: sample.ratio_y,
                reason: String::from(sample.reason),
                revision: sample.revision,
                shiftKey: sample.shift_key,
                totalX: sample.total_x,
                totalY: sample.total_y,
                velocityX: sample.velocity_x,
                velocityY: sample.velocity_y,
                x: sample.x,
                y: sample.y,
            };
            p::dispatch_action(
                true,
                self,
                cx,
                move |__pui_v, __pui_c| {
                    __pui_v.__pui_submit(VerdantDragRegionCommand::Action0(sample), __pui_c)
                },
                |_, _| {},
            );
        }

        pub fn axis_handle(&self) -> p::view_axis::ViewAxisHandle {
            self.view_axis.handle()
        }
    }

    impl g::Render for VerdantDragRegion {
        fn render(&mut self, window: &mut g::Window, cx: &mut Cx<Self>) -> impl g::IntoElement {
            use g::InteractiveElement as _;
            use g::IntoElement as _;
            use g::ParentElement as _;
            use g::StatefulInteractiveElement as _;
            use g::Styled as _;
            let __pui_axis_options = p::view_axis::AxisOptions {
                reverse: false,
                disabled: self.props.disabled,
                read_only: false,
                direction_rtl: false,
                vertical: None,
                contact_basis: None,
                epoch: None,
            };
            self.view_axis.publish(__pui_axis_options);
            let mut node = g::div();
            p::style_tokens(
                &["absolute", "inset-0", "clip"],
                Some(self.resolve_token.as_ref()),
                node.style(),
            );
            if let Some(a) = &self.style_projection {
                a(&self.projection(), node.style());
            }
            node = node.children(self.content.as_ref().map(|content| content(window, cx)));
            p::view_axis::view_axis(
                node,
                self.view_axis.handle(),
                __pui_axis_options,
                cx.weak_entity(),
                cx.entity_id(),
                Self::__pui_axis_sample,
            )
        }
    }
}

pub use self::__pui_generated::*;
