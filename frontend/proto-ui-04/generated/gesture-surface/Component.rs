///Proto "record" at "proto-ui-04/src/gesture-surface.proto.ts":2430-2519.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantGestureSurfaceData0 {
    ///Proto "lease" at "proto-ui-04/src/gesture-surface.proto.ts":2465-2479.
    pub lease: ::core::primitive::f64,
    ///Proto "pointerKind" at "proto-ui-04/src/gesture-surface.proto.ts":2438-2458.
    pub pointerKind: ::std::string::String,
    ///Proto "x" at "proto-ui-04/src/gesture-surface.proto.ts":2486-2496.
    pub x: ::core::primitive::f64,
    ///Proto "y" at "proto-ui-04/src/gesture-surface.proto.ts":2503-2513.
    pub y: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantGestureSurfaceData0,
    right: &VerdantGestureSurfaceData0,
) -> ::core::primitive::bool {
    ((left.lease).to_bits() != (right.lease).to_bits())
        && !((left.lease).is_nan() && (right.lease).is_nan())
        || (left.pointerKind) != (right.pointerKind)
        || ((left.x).to_bits() != (right.x).to_bits())
            && !((left.x).is_nan() && (right.x).is_nan())
        || ((left.y).to_bits() != (right.y).to_bits())
            && !((left.y).is_nan() && (right.y).is_nan())
}
///Proto "record" at "proto-ui-04/src/gesture-surface.proto.ts":2585-2623.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantGestureSurfaceData1 {
    ///Proto "lease" at "proto-ui-04/src/gesture-surface.proto.ts":2608-2621.
    pub lease: ::core::primitive::f64,
    ///Proto "pointerKind" at "proto-ui-04/src/gesture-surface.proto.ts":2587-2607.
    pub pointerKind: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_1(
    left: &VerdantGestureSurfaceData1,
    right: &VerdantGestureSurfaceData1,
) -> ::core::primitive::bool {
    ((left.lease).to_bits() != (right.lease).to_bits())
        && !((left.lease).is_nan() && (right.lease).is_nan())
        || (left.pointerKind) != (right.pointerKind)
}
///Proto "record" at "proto-ui-04/src/gesture-surface.proto.ts":2819-2852.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantGestureSurfaceData2 {
    ///Proto "lease" at "proto-ui-04/src/gesture-surface.proto.ts":2821-2835.
    pub lease: ::core::primitive::f64,
    ///Proto "reason" at "proto-ui-04/src/gesture-surface.proto.ts":2836-2850.
    pub reason: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_2(
    left: &VerdantGestureSurfaceData2,
    right: &VerdantGestureSurfaceData2,
) -> ::core::primitive::bool {
    ((left.lease).to_bits() != (right.lease).to_bits())
        && !((left.lease).is_nan() && (right.lease).is_nan())
        || (left.reason) != (right.reason)
}
///Proto "record" at "proto-ui-04/src/gesture-surface.proto.ts":2920-2939.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantGestureSurfaceData3 {
    ///Proto "command" at "proto-ui-04/src/gesture-surface.proto.ts":2922-2937.
    pub command: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_3(
    left: &VerdantGestureSurfaceData3,
    right: &VerdantGestureSurfaceData3,
) -> ::core::primitive::bool {
    (left.command) != (right.command)
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantGestureSurfaceProps {
    ///Proto "label" at "proto-ui-04/src/gesture-surface.proto.ts":187-225.
    pub label: ::std::string::String,
    ///Proto "commandMode" at "proto-ui-04/src/gesture-surface.proto.ts":233-277.
    pub commandMode: ::std::string::String,
    ///Proto "disabled" at "proto-ui-04/src/gesture-surface.proto.ts":285-330.
    pub disabled: ::core::primitive::bool,
    ///Proto "attached" at "proto-ui-04/src/gesture-surface.proto.ts":338-383.
    pub attached: ::core::primitive::bool,
    ///Proto "threshold" at "proto-ui-04/src/gesture-surface.proto.ts":391-432.
    pub threshold: ::core::primitive::f64,
    ///Proto "authority" at "proto-ui-04/src/gesture-surface.proto.ts":440-482.
    pub authority: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantGestureSurfaceProps {
    pub fn new() -> Self {
        Self {
            label: ::std::string::String::from(""),
            commandMode: ::std::string::String::from(""),
            disabled: false,
            attached: false,
            threshold: ::core::primitive::f64::from_bits(0x0000000000000000_u64),
            authority: ::std::string::String::from(""),
        }
    }
}
impl ::core::default::Default for VerdantGestureSurfaceProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantGestureSurfaceProjection {
    label: ::std::string::String,
    commandMode: ::std::string::String,
    disabled: ::core::primitive::bool,
    attached: ::core::primitive::bool,
    threshold: ::core::primitive::f64,
    authority: ::std::string::String,
    phase: ::std::string::String,
    pointerKind: ::std::string::String,
    lease: ::core::primitive::f64,
    operation: ::std::string::String,
    axis: ::std::string::String,
    originX: ::core::primitive::f64,
    originY: ::core::primitive::f64,
    freeTime: ::core::primitive::bool,
    focused: ::core::primitive::bool,
    active: ::core::primitive::bool,
    dragging: ::core::primitive::bool,
    canBegin: ::core::primitive::bool,
}
#[allow(non_snake_case)]
impl VerdantGestureSurfaceProjection {
    ///Proto "label" at "proto-ui-04/src/gesture-surface.proto.ts":1579-1617.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "commandMode" at "proto-ui-04/src/gesture-surface.proto.ts":1623-1673.
    pub fn commandMode(&self) -> &::core::primitive::str {
        self.commandMode.as_str()
    }
    ///Proto "disabled" at "proto-ui-04/src/gesture-surface.proto.ts":1679-1723.
    pub fn disabled(&self) -> ::core::primitive::bool {
        self.disabled
    }
    ///Proto "attached" at "proto-ui-04/src/gesture-surface.proto.ts":1729-1773.
    pub fn attached(&self) -> ::core::primitive::bool {
        self.attached
    }
    ///Proto "threshold" at "proto-ui-04/src/gesture-surface.proto.ts":1779-1825.
    pub fn threshold(&self) -> ::core::primitive::f64 {
        self.threshold
    }
    ///Proto "authority" at "proto-ui-04/src/gesture-surface.proto.ts":1831-1877.
    pub fn authority(&self) -> &::core::primitive::str {
        self.authority.as_str()
    }
    ///Proto "phase" at "proto-ui-04/src/gesture-surface.proto.ts":1883-1915.
    pub fn phase(&self) -> &::core::primitive::str {
        self.phase.as_str()
    }
    ///Proto "pointerKind" at "proto-ui-04/src/gesture-surface.proto.ts":1921-1965.
    pub fn pointerKind(&self) -> &::core::primitive::str {
        self.pointerKind.as_str()
    }
    ///Proto "lease" at "proto-ui-04/src/gesture-surface.proto.ts":1971-2003.
    pub fn lease(&self) -> ::core::primitive::f64 {
        self.lease
    }
    ///Proto "operation" at "proto-ui-04/src/gesture-surface.proto.ts":2009-2049.
    pub fn operation(&self) -> &::core::primitive::str {
        self.operation.as_str()
    }
    ///Proto "axis" at "proto-ui-04/src/gesture-surface.proto.ts":2055-2085.
    pub fn axis(&self) -> &::core::primitive::str {
        self.axis.as_str()
    }
    ///Proto "originX" at "proto-ui-04/src/gesture-surface.proto.ts":2091-2127.
    pub fn originX(&self) -> ::core::primitive::f64 {
        self.originX
    }
    ///Proto "originY" at "proto-ui-04/src/gesture-surface.proto.ts":2133-2169.
    pub fn originY(&self) -> ::core::primitive::f64 {
        self.originY
    }
    ///Proto "freeTime" at "proto-ui-04/src/gesture-surface.proto.ts":2175-2213.
    pub fn freeTime(&self) -> ::core::primitive::bool {
        self.freeTime
    }
    ///Proto "focused" at "proto-ui-04/src/gesture-surface.proto.ts":2219-2255.
    pub fn focused(&self) -> ::core::primitive::bool {
        self.focused
    }
    ///Proto "active" at "proto-ui-04/src/gesture-surface.proto.ts":2261-2295.
    pub fn active(&self) -> ::core::primitive::bool {
        self.active
    }
    ///Proto "dragging" at "proto-ui-04/src/gesture-surface.proto.ts":2301-2339.
    pub fn dragging(&self) -> ::core::primitive::bool {
        self.dragging
    }
    ///Proto "canBegin" at "proto-ui-04/src/gesture-surface.proto.ts":2345-2383.
    pub fn canBegin(&self) -> ::core::primitive::bool {
        self.canBegin
    }
}
///Proto "VerdantGestureSurface" at "proto-ui-04/src/gesture-surface.proto.ts":76-5924. Authored prototype "verdant-gesture-surface".
#[allow(non_camel_case_types)]
pub struct VerdantGestureSurface {
    props: VerdantGestureSurfaceProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantGestureSurfaceProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    field_0: ::std::string::String,
    field_1: ::std::string::String,
    field_2: ::core::primitive::f64,
    field_3: ::std::string::String,
    field_4: ::std::string::String,
    field_5: ::core::primitive::f64,
    field_6: ::core::primitive::f64,
    field_7: ::core::primitive::bool,
    field_8: ::core::primitive::bool,
    publication: ::proto_ui_gpui_support::PublicationQueue<VerdantGestureSurfaceCommand>,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantGestureSurfaceSignal {
    ///Proto "contactStarted" at "proto-ui-04/src/gesture-surface.proto.ts":2413-2538.
    contactStarted(VerdantGestureSurfaceData0),
    ///Proto "contactDragging" at "proto-ui-04/src/gesture-surface.proto.ts":2568-2655.
    contactDragging(VerdantGestureSurfaceData1),
    ///Proto "contactFinished" at "proto-ui-04/src/gesture-surface.proto.ts":2685-2772.
    contactFinished(VerdantGestureSurfaceData1),
    ///Proto "contactCanceled" at "proto-ui-04/src/gesture-surface.proto.ts":2802-2872.
    contactCanceled(VerdantGestureSurfaceData2),
    ///Proto "commandRequested" at "proto-ui-04/src/gesture-surface.proto.ts":2903-2960.
    commandRequested(VerdantGestureSurfaceData3),
}
impl ::gpui::EventEmitter<VerdantGestureSurfaceSignal> for VerdantGestureSurface {}
#[allow(non_camel_case_types)]
pub struct VerdantGestureSurfaceActions<'a, 'app> {
    owner: &'a mut VerdantGestureSurface,
    cx: &'a mut ::gpui::Context<'app, VerdantGestureSurface>,
}
#[allow(non_snake_case)]
impl VerdantGestureSurfaceActions<'_, '_> {
    ///Proto "begin" at "proto-ui-04/src/gesture-surface.proto.ts":2981-3555.
    pub fn begin(
        &mut self,
        kind: ::std::string::String,
        nextLease: ::core::primitive::f64,
        x: ::core::primitive::f64,
        y: ::core::primitive::f64,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (kind, nextLease, x, y),
            |view, cx, (argument_0, argument_1, argument_2, argument_3)| {
                view
                    .__pui_submit(
                        VerdantGestureSurfaceCommand::Action28(
                            argument_0,
                            argument_1,
                            argument_2,
                            argument_3,
                        ),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "sample" at "proto-ui-04/src/gesture-surface.proto.ts":3577-4063.
    pub fn sample(
        &mut self,
        kind: ::std::string::String,
        crossedThreshold: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (kind, crossedThreshold),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantGestureSurfaceCommand::Action29(argument_0, argument_1),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "setIntent" at "proto-ui-04/src/gesture-surface.proto.ts":4088-4316.
    pub fn setIntent(
        &mut self,
        nextOp: ::std::string::String,
        nextAxis: ::std::string::String,
        nextFreeTime: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextOp, nextAxis, nextFreeTime),
            |view, cx, (argument_0, argument_1, argument_2)| {
                view
                    .__pui_submit(
                        VerdantGestureSurfaceCommand::Action30(
                            argument_0,
                            argument_1,
                            argument_2,
                        ),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "finish" at "proto-ui-04/src/gesture-surface.proto.ts":4338-4787.
    pub fn finish(
        &mut self,
        kind: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (kind,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantGestureSurfaceCommand::Action31(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "cancel" at "proto-ui-04/src/gesture-surface.proto.ts":4809-5222.
    pub fn cancel(
        &mut self,
        reason: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (reason,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantGestureSurfaceCommand::Action32(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "emitCommand" at "proto-ui-04/src/gesture-surface.proto.ts":5249-5399.
    pub fn emitCommand(
        &mut self,
        command: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (command,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantGestureSurfaceCommand::Action33(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "setFocused" at "proto-ui-04/src/gesture-surface.proto.ts":5425-5526.
    pub fn setFocused(
        &mut self,
        nextFocused: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextFocused,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantGestureSurfaceCommand::Action34(argument_0), cx)
            },
            |_, _| {},
        )
    }
}
#[allow(non_camel_case_types)]
enum VerdantGestureSurfaceCommand {
    Props(VerdantGestureSurfaceProps),
    Action28(
        ::std::string::String,
        ::core::primitive::f64,
        ::core::primitive::f64,
        ::core::primitive::f64,
    ),
    Action29(::std::string::String, ::core::primitive::bool),
    Action30(::std::string::String, ::std::string::String, ::core::primitive::bool),
    Action31(::std::string::String),
    Action32(::std::string::String),
    Action33(::std::string::String),
    Action34(::core::primitive::bool),
}
#[allow(non_snake_case)]
impl VerdantGestureSurface {
    ///Proto "canBegin" at "proto-ui-04/src/gesture-surface.proto.ts":1437-1572.
    #[allow(unused_variables)]
    fn __pui_f27_b0(
        input_p3: &::core::primitive::bool,
        input_p2: &::core::primitive::bool,
        input_f0: &::std::string::String,
    ) -> ::core::primitive::bool {
        let local_0: ::core::primitive::bool;
        let local_1: ::core::primitive::bool;
        if *input_p3 {
            local_0 = !(*input_p2);
        } else {
            local_0 = false;
        }
        if local_0 {
            local_1 = ((input_f0).as_str()) == ("idle");
        } else {
            local_1 = false;
        }
        local_1
    }
    pub fn new(props: VerdantGestureSurfaceProps) -> Self {
        let field_0 = ::std::string::String::from("idle");
        let field_1 = ::std::string::String::from("");
        let field_2 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        let field_3 = ::std::string::String::from("");
        let field_4 = ::std::string::String::from("");
        let field_5 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        let field_6 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        let field_7 = false;
        let field_8 = false;
        Self {
            props,
            appearance: ::core::option::Option::None,
            field_0,
            field_1,
            field_2,
            field_3,
            field_4,
            field_5,
            field_6,
            field_7,
            field_8,
            publication: ::core::default::Default::default(),
        }
    }
    pub fn with_appearance(
        mut self,
        style: impl ::core::ops::Fn(
            &VerdantGestureSurfaceProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantGestureSurfaceProjection {
        VerdantGestureSurfaceProjection {
            label: ::std::string::String::from((&self.props.label).as_str()),
            commandMode: ::std::string::String::from((&self.props.commandMode).as_str()),
            disabled: *&self.props.disabled,
            attached: *&self.props.attached,
            threshold: *&self.props.threshold,
            authority: ::std::string::String::from((&self.props.authority).as_str()),
            phase: ::std::string::String::from((&self.field_0).as_str()),
            pointerKind: ::std::string::String::from((&self.field_1).as_str()),
            lease: *&self.field_2,
            operation: ::std::string::String::from((&self.field_3).as_str()),
            axis: ::std::string::String::from((&self.field_4).as_str()),
            originX: *&self.field_5,
            originY: *&self.field_6,
            freeTime: *&self.field_7,
            focused: *&self.field_8,
            active: !(((&self.field_0).as_str()) == ("idle")),
            dragging: ((&self.field_0).as_str()) == ("dragging"),
            canBegin: Self::__pui_f27_b0(
                &self.props.attached,
                &self.props.disabled,
                &self.field_0,
            ),
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantGestureSurfaceProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantGestureSurfaceCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantGestureSurfaceProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.label) != (props.label)
            || (self.props.commandMode) != (props.commandMode)
            || (self.props.disabled) != (props.disabled)
            || (self.props.attached) != (props.attached)
            || ((self.props.threshold).to_bits() != (props.threshold).to_bits())
                && !((self.props.threshold).is_nan() && (props.threshold).is_nan())
            || (self.props.authority) != (props.authority);
        self.props = props;
        if changed {
            cx.notify();
            self.publication.after_effects(cx, Self::__pui_resume);
        }
    }
    pub fn actions<'a, 'app>(
        &'a mut self,
        cx: &'a mut ::gpui::Context<'app, Self>,
    ) -> VerdantGestureSurfaceActions<'a, 'app> {
        VerdantGestureSurfaceActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantGestureSurfaceCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match self.publication.admit(command) {
            ::core::option::Option::Some(command) => self.__pui_run(command, cx),
            ::core::option::Option::None => {
                ::proto_ui_gpui_support::ActionOutcome::Queued
            }
        }
    }
    fn __pui_resume(&mut self, cx: &mut ::gpui::Context<Self>) {
        self.publication.resume();
        while let ::core::option::Option::Some(command) = self.publication.next_ready() {
            self.__pui_run(command, cx);
        }
    }
    fn __pui_run(
        &mut self,
        command: VerdantGestureSurfaceCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantGestureSurfaceCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantGestureSurfaceCommand::Action28(
                argument_0,
                argument_1,
                argument_2,
                argument_3,
            ) => {
                let mut changed = false;
                let local_4: ::core::primitive::bool;
                let local_5: ::core::primitive::bool;
                if !(*&self.props.attached) {
                    local_4 = true;
                } else {
                    local_4 = *&self.props.disabled;
                }
                if local_4 {
                    local_5 = true;
                } else {
                    local_5 = !(((&self.field_0).as_str()) == ("idle"));
                }
                if local_5 {
                    return {
                        if changed {
                            ::proto_ui_gpui_support::publish_action(
                                cx,
                                |cx| {
                                    cx.notify();
                                    &mut self.publication
                                },
                                Self::__pui_resume,
                            );
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                {
                    let next = ::std::string::String::from("pressed");
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    let next = ::std::string::String::from((argument_0).as_str());
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                {
                    let next = argument_1;
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_4) != (next);
                    self.field_4 = next;
                }
                {
                    let next = argument_2;
                    changed
                        |= ((self.field_5).to_bits() != (next).to_bits())
                            && !((self.field_5).is_nan() && (next).is_nan());
                    self.field_5 = next;
                }
                {
                    let next = argument_3;
                    changed
                        |= ((self.field_6).to_bits() != (next).to_bits())
                            && !((self.field_6).is_nan() && (next).is_nan());
                    self.field_6 = next;
                }
                {
                    let next = false;
                    changed |= (self.field_7) != (next);
                    self.field_7 = next;
                }
                {
                    let signal = VerdantGestureSurfaceSignal::contactStarted(VerdantGestureSurfaceData0 {
                        pointerKind: ::std::string::String::from((argument_0).as_str()),
                        lease: argument_1,
                        x: argument_2,
                        y: argument_3,
                    });
                    ::proto_ui_gpui_support::publish_action(
                        cx,
                        |cx| {
                            if changed {
                                cx.notify();
                            }
                            cx.emit(signal);
                            &mut self.publication
                        },
                        Self::__pui_resume,
                    );
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantGestureSurfaceCommand::Action29(argument_0, argument_1) => {
                let mut changed = false;
                let local_2: ::core::primitive::bool;
                let local_3: ::core::primitive::bool;
                let local_4: ::core::primitive::bool;
                if !(*&self.props.attached) {
                    local_2 = true;
                } else {
                    local_2 = *&self.props.disabled;
                }
                if local_2 {
                    return {
                        if changed {
                            ::proto_ui_gpui_support::publish_action(
                                cx,
                                |cx| {
                                    cx.notify();
                                    &mut self.publication
                                },
                                Self::__pui_resume,
                            );
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                let local_5: ::std::string::String = ::std::string::String::from(
                    (&self.field_0).as_str(),
                );
                if ((local_5).as_str()) == ("idle") {
                    local_3 = true;
                } else {
                    local_3 = !(((&self.field_1).as_str()) == ((argument_0).as_str()));
                }
                if local_3 {
                    return {
                        if changed {
                            ::proto_ui_gpui_support::publish_action(
                                cx,
                                |cx| {
                                    cx.notify();
                                    &mut self.publication
                                },
                                Self::__pui_resume,
                            );
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                if ((local_5).as_str()) == ("pressed") {
                    local_4 = !(argument_1);
                } else {
                    local_4 = false;
                }
                if local_4 {
                    return {
                        if changed {
                            ::proto_ui_gpui_support::publish_action(
                                cx,
                                |cx| {
                                    cx.notify();
                                    &mut self.publication
                                },
                                Self::__pui_resume,
                            );
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                if !(((local_5).as_str()) == ("dragging")) {
                    {
                        let next = ::std::string::String::from("dragging");
                        changed |= (self.field_0) != (next);
                        self.field_0 = next;
                    }
                    {
                        let signal = VerdantGestureSurfaceSignal::contactDragging(VerdantGestureSurfaceData1 {
                            pointerKind: ::std::string::String::from(
                                (argument_0).as_str(),
                            ),
                            lease: *&self.field_2,
                        });
                        ::proto_ui_gpui_support::publish_action(
                            cx,
                            |cx| {
                                if changed {
                                    cx.notify();
                                }
                                cx.emit(signal);
                                &mut self.publication
                            },
                            Self::__pui_resume,
                        );
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    }
                } else {
                    {
                        if changed {
                            ::proto_ui_gpui_support::publish_action(
                                cx,
                                |cx| {
                                    cx.notify();
                                    &mut self.publication
                                },
                                Self::__pui_resume,
                            );
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    }
                }
            }
            VerdantGestureSurfaceCommand::Action30(
                argument_0,
                argument_1,
                argument_2,
            ) => {
                let mut changed = false;
                {
                    let next = ::std::string::String::from((argument_0).as_str());
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                {
                    let next = ::std::string::String::from((argument_1).as_str());
                    changed |= (self.field_4) != (next);
                    self.field_4 = next;
                }
                {
                    let next = argument_2;
                    changed |= (self.field_7) != (next);
                    self.field_7 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantGestureSurfaceCommand::Action31(argument_0) => {
                let mut changed = false;
                let local_1: ::core::primitive::bool;
                let local_2: ::std::string::String = ::std::string::String::from(
                    (&self.field_0).as_str(),
                );
                if ((local_2).as_str()) == ("idle") {
                    local_1 = true;
                } else {
                    local_1 = !(((&self.field_1).as_str()) == ((argument_0).as_str()));
                }
                if local_1 {
                    return {
                        if changed {
                            ::proto_ui_gpui_support::publish_action(
                                cx,
                                |cx| {
                                    cx.notify();
                                    &mut self.publication
                                },
                                Self::__pui_resume,
                            );
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                let local_3: ::core::primitive::f64 = *&self.field_2;
                {
                    let next = ::std::string::String::from("idle");
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                {
                    let next = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_4) != (next);
                    self.field_4 = next;
                }
                {
                    let next = false;
                    changed |= (self.field_7) != (next);
                    self.field_7 = next;
                }
                {
                    let signal = VerdantGestureSurfaceSignal::contactFinished(VerdantGestureSurfaceData1 {
                        pointerKind: ::std::string::String::from((argument_0).as_str()),
                        lease: local_3,
                    });
                    ::proto_ui_gpui_support::publish_action(
                        cx,
                        |cx| {
                            if changed {
                                cx.notify();
                            }
                            cx.emit(signal);
                            &mut self.publication
                        },
                        Self::__pui_resume,
                    );
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantGestureSurfaceCommand::Action32(argument_0) => {
                let mut changed = false;
                let local_1: ::core::primitive::bool = !(((&self.field_0).as_str())
                    == ("idle"));
                let local_2: ::core::primitive::f64 = *&self.field_2;
                {
                    let next = ::std::string::String::from("idle");
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                {
                    let next = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_4) != (next);
                    self.field_4 = next;
                }
                {
                    let next = false;
                    changed |= (self.field_7) != (next);
                    self.field_7 = next;
                }
                if local_1 {
                    {
                        let signal = VerdantGestureSurfaceSignal::contactCanceled(VerdantGestureSurfaceData2 {
                            lease: local_2,
                            reason: ::std::string::String::from((argument_0).as_str()),
                        });
                        ::proto_ui_gpui_support::publish_action(
                            cx,
                            |cx| {
                                if changed {
                                    cx.notify();
                                }
                                cx.emit(signal);
                                &mut self.publication
                            },
                            Self::__pui_resume,
                        );
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    }
                } else {
                    {
                        if changed {
                            ::proto_ui_gpui_support::publish_action(
                                cx,
                                |cx| {
                                    cx.notify();
                                    &mut self.publication
                                },
                                Self::__pui_resume,
                            );
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    }
                }
            }
            VerdantGestureSurfaceCommand::Action33(argument_0) => {
                if *&self.props.disabled {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantGestureSurfaceSignal::commandRequested(VerdantGestureSurfaceData3 {
                        command: ::std::string::String::from((argument_0).as_str()),
                    });
                    ::proto_ui_gpui_support::publish_action(
                        cx,
                        |cx| {
                            cx.emit(signal);
                            &mut self.publication
                        },
                        Self::__pui_resume,
                    );
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantGestureSurfaceCommand::Action34(argument_0) => {
                let mut changed = false;
                {
                    let next = argument_0;
                    changed |= (self.field_8) != (next);
                    self.field_8 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
        }
    }
}
impl ::gpui::Render for VerdantGestureSurface {
    #[allow(unused_variables, unused_mut, unused_imports)]
    fn render(
        &mut self,
        _window: &mut ::gpui::Window,
        cx: &mut ::gpui::Context<Self>,
    ) -> impl ::gpui::IntoElement {
        use ::gpui::{
            ParentElement as _, Styled as _, InteractiveElement as _,
            StatefulInteractiveElement as _,
        };
        //Proto "text region" at "proto-ui-04/src/gesture-surface.proto.ts":5888-5913.
        let text_1 = ::gpui::SharedString::from(
            ::std::string::String::from((&self.props.label).as_str()),
        );
        {
            //Proto "div" at "proto-ui-04/src/gesture-surface.proto.ts":5864-5915.
            let mut node = ::gpui::div();
            if let ::core::option::Option::Some(appearance) = &self.appearance {
                appearance(&self.projection(), node.style());
            }
            node = node
                .child(
                    ::gpui::Text::new(
                        ("VerdantGestureSurface/1", cx.entity_id()).into(),
                        text_1,
                    ),
                );
            node
        }
    }
}
