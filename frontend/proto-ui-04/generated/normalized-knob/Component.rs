///Proto "record" at "proto-ui-04/src/normalized-knob.proto.ts":2032-2054.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantNormalizedKnobData0 {
    ///Proto "normalized" at "proto-ui-04/src/normalized-knob.proto.ts":2034-2052.
    pub normalized: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantNormalizedKnobData0,
    right: &VerdantNormalizedKnobData0,
) -> ::core::primitive::bool {
    ((left.normalized).to_bits() != (right.normalized).to_bits())
        && !((left.normalized).is_nan() && (right.normalized).is_nan())
}
///Proto "record" at "proto-ui-04/src/normalized-knob.proto.ts":2114-2168.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantNormalizedKnobData1 {
    ///Proto "normalized" at "proto-ui-04/src/normalized-knob.proto.ts":2116-2135.
    pub normalized: ::core::primitive::f64,
    ///Proto "origin" at "proto-ui-04/src/normalized-knob.proto.ts":2136-2151.
    pub origin: ::core::primitive::f64,
    ///Proto "reset" at "proto-ui-04/src/normalized-knob.proto.ts":2152-2166.
    pub reset: ::core::primitive::bool,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_1(
    left: &VerdantNormalizedKnobData1,
    right: &VerdantNormalizedKnobData1,
) -> ::core::primitive::bool {
    ((left.normalized).to_bits() != (right.normalized).to_bits())
        && !((left.normalized).is_nan() && (right.normalized).is_nan())
        || ((left.origin).to_bits() != (right.origin).to_bits())
            && !((left.origin).is_nan() && (right.origin).is_nan())
        || (left.reset) != (right.reset)
}
///Proto "record" at "proto-ui-04/src/normalized-knob.proto.ts":2245-2280.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantNormalizedKnobData2 {
    ///Proto "reason" at "proto-ui-04/src/normalized-knob.proto.ts":2264-2278.
    pub reason: ::std::string::String,
    ///Proto "restore" at "proto-ui-04/src/normalized-knob.proto.ts":2247-2263.
    pub restore: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_2(
    left: &VerdantNormalizedKnobData2,
    right: &VerdantNormalizedKnobData2,
) -> ::core::primitive::bool {
    (left.reason) != (right.reason)
        || ((left.restore).to_bits() != (right.restore).to_bits())
            && !((left.restore).is_nan() && (right.restore).is_nan())
}
///Proto "record" at "proto-ui-04/src/normalized-knob.proto.ts":2365-2382.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantNormalizedKnobData3 {
    ///Proto "label" at "proto-ui-04/src/normalized-knob.proto.ts":2367-2380.
    pub label: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_3(
    left: &VerdantNormalizedKnobData3,
    right: &VerdantNormalizedKnobData3,
) -> ::core::primitive::bool {
    (left.label) != (right.label)
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantNormalizedKnobProps {
    ///Proto "label" at "proto-ui-04/src/normalized-knob.proto.ts":187-225.
    pub label: ::std::string::String,
    ///Proto "acceptedNorm" at "proto-ui-04/src/normalized-knob.proto.ts":233-277.
    pub acceptedNorm: ::core::primitive::f64,
    ///Proto "defaultNorm" at "proto-ui-04/src/normalized-knob.proto.ts":285-328.
    pub defaultNorm: ::core::primitive::f64,
    ///Proto "stepNorm" at "proto-ui-04/src/normalized-knob.proto.ts":336-379.
    pub stepNorm: ::core::primitive::f64,
    ///Proto "disabled" at "proto-ui-04/src/normalized-knob.proto.ts":387-432.
    pub disabled: ::core::primitive::bool,
    ///Proto "basisKey" at "proto-ui-04/src/normalized-knob.proto.ts":440-481.
    pub basisKey: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantNormalizedKnobProps {
    pub fn new() -> Self {
        Self {
            label: ::std::string::String::from(""),
            acceptedNorm: ::core::primitive::f64::from_bits(0x0000000000000000_u64),
            defaultNorm: ::core::primitive::f64::from_bits(0x0000000000000000_u64),
            stepNorm: ::core::primitive::f64::from_bits(0x3f847ae147ae147b_u64),
            disabled: false,
            basisKey: ::std::string::String::from(""),
        }
    }
}
impl ::core::default::Default for VerdantNormalizedKnobProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantNormalizedKnobProjection {
    label: ::std::string::String,
    acceptedNorm: ::core::primitive::f64,
    defaultNorm: ::core::primitive::f64,
    stepNorm: ::core::primitive::f64,
    disabled: ::core::primitive::bool,
    basisKey: ::std::string::String,
    phase: ::std::string::String,
    liveNorm: ::core::primitive::f64,
    initialNorm: ::core::primitive::f64,
    inputKind: ::std::string::String,
    focused: ::core::primitive::bool,
    active: ::core::primitive::bool,
    dragging: ::core::primitive::bool,
    displayNorm: ::core::primitive::f64,
}
#[allow(non_snake_case)]
impl VerdantNormalizedKnobProjection {
    ///Proto "label" at "proto-ui-04/src/normalized-knob.proto.ts":1331-1369.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "acceptedNorm" at "proto-ui-04/src/normalized-knob.proto.ts":1375-1427.
    pub fn acceptedNorm(&self) -> ::core::primitive::f64 {
        self.acceptedNorm
    }
    ///Proto "defaultNorm" at "proto-ui-04/src/normalized-knob.proto.ts":1433-1483.
    pub fn defaultNorm(&self) -> ::core::primitive::f64 {
        self.defaultNorm
    }
    ///Proto "stepNorm" at "proto-ui-04/src/normalized-knob.proto.ts":1489-1533.
    pub fn stepNorm(&self) -> ::core::primitive::f64 {
        self.stepNorm
    }
    ///Proto "disabled" at "proto-ui-04/src/normalized-knob.proto.ts":1539-1583.
    pub fn disabled(&self) -> ::core::primitive::bool {
        self.disabled
    }
    ///Proto "basisKey" at "proto-ui-04/src/normalized-knob.proto.ts":1589-1633.
    pub fn basisKey(&self) -> &::core::primitive::str {
        self.basisKey.as_str()
    }
    ///Proto "phase" at "proto-ui-04/src/normalized-knob.proto.ts":1639-1671.
    pub fn phase(&self) -> &::core::primitive::str {
        self.phase.as_str()
    }
    ///Proto "liveNorm" at "proto-ui-04/src/normalized-knob.proto.ts":1677-1715.
    pub fn liveNorm(&self) -> ::core::primitive::f64 {
        self.liveNorm
    }
    ///Proto "initialNorm" at "proto-ui-04/src/normalized-knob.proto.ts":1721-1765.
    pub fn initialNorm(&self) -> ::core::primitive::f64 {
        self.initialNorm
    }
    ///Proto "inputKind" at "proto-ui-04/src/normalized-knob.proto.ts":1771-1811.
    pub fn inputKind(&self) -> &::core::primitive::str {
        self.inputKind.as_str()
    }
    ///Proto "focused" at "proto-ui-04/src/normalized-knob.proto.ts":1817-1853.
    pub fn focused(&self) -> ::core::primitive::bool {
        self.focused
    }
    ///Proto "active" at "proto-ui-04/src/normalized-knob.proto.ts":1859-1893.
    pub fn active(&self) -> ::core::primitive::bool {
        self.active
    }
    ///Proto "dragging" at "proto-ui-04/src/normalized-knob.proto.ts":1899-1937.
    pub fn dragging(&self) -> ::core::primitive::bool {
        self.dragging
    }
    ///Proto "displayNorm" at "proto-ui-04/src/normalized-knob.proto.ts":1943-1987.
    pub fn displayNorm(&self) -> ::core::primitive::f64 {
        self.displayNorm
    }
}
///Proto "VerdantNormalizedKnob" at "proto-ui-04/src/normalized-knob.proto.ts":76-5780. Authored prototype "verdant-normalized-knob".
#[allow(non_camel_case_types)]
pub struct VerdantNormalizedKnob {
    props: VerdantNormalizedKnobProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantNormalizedKnobProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    field_0: ::std::string::String,
    field_1: ::core::primitive::f64,
    field_2: ::core::primitive::f64,
    field_3: ::std::string::String,
    field_4: ::core::primitive::bool,
    publication: ::proto_ui_gpui_support::PublicationQueue<VerdantNormalizedKnobCommand>,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantNormalizedKnobSignal {
    ///Proto "valuePreview" at "proto-ui-04/src/normalized-knob.proto.ts":2015-2071.
    valuePreview(VerdantNormalizedKnobData0),
    ///Proto "valueCommit" at "proto-ui-04/src/normalized-knob.proto.ts":2097-2196.
    valueCommit(VerdantNormalizedKnobData1),
    ///Proto "interactionCancel" at "proto-ui-04/src/normalized-knob.proto.ts":2228-2314.
    interactionCancel(VerdantNormalizedKnobData2),
    ///Proto "exactEntryRequested" at "proto-ui-04/src/normalized-knob.proto.ts":2348-2406.
    exactEntryRequested(VerdantNormalizedKnobData3),
}
impl ::gpui::EventEmitter<VerdantNormalizedKnobSignal> for VerdantNormalizedKnob {}
#[allow(non_camel_case_types)]
pub struct VerdantNormalizedKnobActions<'a, 'app> {
    owner: &'a mut VerdantNormalizedKnob,
    cx: &'a mut ::gpui::Context<'app, VerdantNormalizedKnob>,
}
#[allow(non_snake_case)]
impl VerdantNormalizedKnobActions<'_, '_> {
    ///Proto "begin" at "proto-ui-04/src/normalized-knob.proto.ts":2427-3008.
    pub fn begin(
        &mut self,
        input: ::std::string::String,
        reset: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (input, reset),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantNormalizedKnobCommand::Action20(argument_0, argument_1),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "preview" at "proto-ui-04/src/normalized-knob.proto.ts":3031-3422.
    pub fn preview(
        &mut self,
        nextNorm: ::core::primitive::f64,
        crossedThreshold: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextNorm, crossedThreshold),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantNormalizedKnobCommand::Action21(argument_0, argument_1),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "finish" at "proto-ui-04/src/normalized-knob.proto.ts":3444-4040.
    pub fn finish(
        &mut self,
        finalNorm: ::core::primitive::f64,
        shouldCommit: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (finalNorm, shouldCommit),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantNormalizedKnobCommand::Action22(argument_0, argument_1),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "commitDirect" at "proto-ui-04/src/normalized-knob.proto.ts":4068-4416.
    pub fn commitDirect(
        &mut self,
        nextNorm: ::core::primitive::f64,
        reset: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextNorm, reset),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantNormalizedKnobCommand::Action23(argument_0, argument_1),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "cancel" at "proto-ui-04/src/normalized-knob.proto.ts":4438-4789.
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
                view.__pui_submit(VerdantNormalizedKnobCommand::Action24(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "syncIdle" at "proto-ui-04/src/normalized-knob.proto.ts":4813-4995.
    pub fn syncIdle(
        &mut self,
        accepted: ::core::primitive::f64,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (accepted,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantNormalizedKnobCommand::Action25(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "requestExactEntry" at "proto-ui-04/src/normalized-knob.proto.ts":5028-5190.
    pub fn requestExactEntry(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantNormalizedKnobCommand::Action26(), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "setFocused" at "proto-ui-04/src/normalized-knob.proto.ts":5216-5317.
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
                view.__pui_submit(VerdantNormalizedKnobCommand::Action27(argument_0), cx)
            },
            |_, _| {},
        )
    }
}
#[allow(non_camel_case_types)]
enum VerdantNormalizedKnobCommand {
    Props(VerdantNormalizedKnobProps),
    Action20(::std::string::String, ::core::primitive::bool),
    Action21(::core::primitive::f64, ::core::primitive::bool),
    Action22(::core::primitive::f64, ::core::primitive::bool),
    Action23(::core::primitive::f64, ::core::primitive::bool),
    Action24(::std::string::String),
    Action25(::core::primitive::f64),
    Action26(),
    Action27(::core::primitive::bool),
}
#[allow(non_snake_case)]
impl VerdantNormalizedKnob {
    ///Proto "displayNorm" at "proto-ui-04/src/normalized-knob.proto.ts":1198-1324.
    #[allow(unused_variables)]
    fn __pui_f19_b0(
        input_f0: &::std::string::String,
        input_p1: &::core::primitive::f64,
        input_f1: &::core::primitive::f64,
    ) -> ::core::primitive::f64 {
        if ((input_f0).as_str()) == ("idle") {
            return *input_p1;
        }
        *input_f1
    }
    pub fn new(props: VerdantNormalizedKnobProps) -> Self {
        let field_0 = ::std::string::String::from("idle");
        let field_1 = *&props.acceptedNorm;
        let field_2 = *&props.acceptedNorm;
        let field_3 = ::std::string::String::from("");
        let field_4 = false;
        Self {
            props,
            appearance: ::core::option::Option::None,
            field_0,
            field_1,
            field_2,
            field_3,
            field_4,
            publication: ::core::default::Default::default(),
        }
    }
    pub fn with_appearance(
        mut self,
        style: impl ::core::ops::Fn(
            &VerdantNormalizedKnobProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantNormalizedKnobProjection {
        VerdantNormalizedKnobProjection {
            label: ::std::string::String::from((&self.props.label).as_str()),
            acceptedNorm: *&self.props.acceptedNorm,
            defaultNorm: *&self.props.defaultNorm,
            stepNorm: *&self.props.stepNorm,
            disabled: *&self.props.disabled,
            basisKey: ::std::string::String::from((&self.props.basisKey).as_str()),
            phase: ::std::string::String::from((&self.field_0).as_str()),
            liveNorm: *&self.field_1,
            initialNorm: *&self.field_2,
            inputKind: ::std::string::String::from((&self.field_3).as_str()),
            focused: *&self.field_4,
            active: !(((&self.field_0).as_str()) == ("idle")),
            dragging: ((&self.field_0).as_str()) == ("dragging"),
            displayNorm: Self::__pui_f19_b0(
                &self.field_0,
                &self.props.acceptedNorm,
                &self.field_1,
            ),
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantNormalizedKnobProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantNormalizedKnobCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantNormalizedKnobProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.label) != (props.label)
            || ((self.props.acceptedNorm).to_bits() != (props.acceptedNorm).to_bits())
                && !((self.props.acceptedNorm).is_nan() && (props.acceptedNorm).is_nan())
            || ((self.props.defaultNorm).to_bits() != (props.defaultNorm).to_bits())
                && !((self.props.defaultNorm).is_nan() && (props.defaultNorm).is_nan())
            || ((self.props.stepNorm).to_bits() != (props.stepNorm).to_bits())
                && !((self.props.stepNorm).is_nan() && (props.stepNorm).is_nan())
            || (self.props.disabled) != (props.disabled)
            || (self.props.basisKey) != (props.basisKey);
        self.props = props;
        if changed {
            cx.notify();
            self.publication.after_effects(cx, Self::__pui_resume);
        }
    }
    pub fn actions<'a, 'app>(
        &'a mut self,
        cx: &'a mut ::gpui::Context<'app, Self>,
    ) -> VerdantNormalizedKnobActions<'a, 'app> {
        VerdantNormalizedKnobActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantNormalizedKnobCommand,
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
        command: VerdantNormalizedKnobCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantNormalizedKnobCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantNormalizedKnobCommand::Action20(argument_0, argument_1) => {
                let mut changed = false;
                let previous_0 = self.field_0.clone();
                let previous_1 = self.field_1.clone();
                let previous_3 = self.field_3.clone();
                if *&self.props.disabled {
                    return {
                        if changed || (previous_0) != (self.field_0)
                            || ((previous_1).to_bits() != (self.field_1).to_bits())
                                && !((previous_1).is_nan() && (self.field_1).is_nan())
                            || (previous_3) != (self.field_3)
                        {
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
                let local_2: ::core::primitive::f64 = *&self.props.acceptedNorm;
                if argument_1 {
                    let local_3: ::core::primitive::f64 = *&self.props.defaultNorm;
                    self.field_0 = ::std::string::String::from("idle");
                    self.field_3 = ::std::string::String::from("");
                    self.field_1 = local_2;
                    return {
                        let signal = VerdantNormalizedKnobSignal::valueCommit(VerdantNormalizedKnobData1 {
                            normalized: local_3,
                            origin: local_2,
                            reset: true,
                        });
                        ::proto_ui_gpui_support::publish_action(
                            cx,
                            |cx| {
                                if changed || (previous_0) != (self.field_0)
                                    || ((previous_1).to_bits() != (self.field_1).to_bits())
                                        && !((previous_1).is_nan() && (self.field_1).is_nan())
                                    || (previous_3) != (self.field_3)
                                {
                                    cx.notify();
                                }
                                cx.emit(signal);
                                &mut self.publication
                            },
                            Self::__pui_resume,
                        );
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                self.field_0 = ::std::string::String::from("armed");
                self.field_3 = ::std::string::String::from((argument_0).as_str());
                {
                    let next = local_2;
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                self.field_1 = local_2;
                {
                    if changed || (previous_0) != (self.field_0)
                        || ((previous_1).to_bits() != (self.field_1).to_bits())
                            && !((previous_1).is_nan() && (self.field_1).is_nan())
                        || (previous_3) != (self.field_3)
                    {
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
            VerdantNormalizedKnobCommand::Action21(argument_0, argument_1) => {
                let mut changed = false;
                let local_2: ::core::primitive::bool;
                if *&self.props.disabled {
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
                let local_3: ::std::string::String = ::std::string::String::from(
                    (&self.field_0).as_str(),
                );
                if ((local_3).as_str()) == ("idle") {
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
                if ((local_3).as_str()) == ("armed") {
                    local_2 = !(argument_1);
                } else {
                    local_2 = false;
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
                {
                    let next = ::std::string::String::from("dragging");
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    let next = argument_0;
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                {
                    let signal = VerdantNormalizedKnobSignal::valuePreview(VerdantNormalizedKnobData0 {
                        normalized: argument_0,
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
            VerdantNormalizedKnobCommand::Action22(argument_0, argument_1) => {
                let mut changed = false;
                let local_2: ::core::primitive::bool;
                let local_3: ::std::string::String = ::std::string::String::from(
                    (&self.field_0).as_str(),
                );
                let local_4: ::core::primitive::f64 = *&self.props.acceptedNorm;
                let local_5: ::core::primitive::f64 = *&self.field_2;
                {
                    let next = ::std::string::String::from("idle");
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                {
                    let next = local_4;
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                if ((local_3).as_str()) == ("idle") {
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
                if argument_1 {
                    local_2 = ((local_3).as_str()) == ("dragging");
                } else {
                    local_2 = false;
                }
                if local_2 {
                    {
                        let signal = VerdantNormalizedKnobSignal::valueCommit(VerdantNormalizedKnobData1 {
                            normalized: argument_0,
                            origin: local_5,
                            reset: false,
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
                        let signal = VerdantNormalizedKnobSignal::interactionCancel(VerdantNormalizedKnobData2 {
                            restore: local_4,
                            reason: ::std::string::String::from("release-without-drag"),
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
            }
            VerdantNormalizedKnobCommand::Action23(argument_0, argument_1) => {
                let mut changed = false;
                if *&self.props.disabled {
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
                let local_2: ::core::primitive::f64 = *&self.props.acceptedNorm;
                {
                    let next = ::std::string::String::from("idle");
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                {
                    let next = local_2;
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                {
                    let signal = VerdantNormalizedKnobSignal::valueCommit(VerdantNormalizedKnobData1 {
                        normalized: argument_0,
                        origin: local_2,
                        reset: argument_1,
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
            VerdantNormalizedKnobCommand::Action24(argument_0) => {
                let mut changed = false;
                let local_1: ::core::primitive::bool = !(((&self.field_0).as_str())
                    == ("idle"));
                let local_2: ::core::primitive::f64 = *&self.props.acceptedNorm;
                {
                    let next = ::std::string::String::from("idle");
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                {
                    let next = local_2;
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                if local_1 {
                    {
                        let signal = VerdantNormalizedKnobSignal::interactionCancel(VerdantNormalizedKnobData2 {
                            restore: local_2,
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
            VerdantNormalizedKnobCommand::Action25(argument_0) => {
                let mut changed = false;
                if ((&self.field_0).as_str()) == ("idle") {
                    {
                        let next = argument_0;
                        changed
                            |= ((self.field_1).to_bits() != (next).to_bits())
                                && !((self.field_1).is_nan() && (next).is_nan());
                        self.field_1 = next;
                    }
                    {
                        let next = argument_0;
                        changed
                            |= ((self.field_2).to_bits() != (next).to_bits())
                                && !((self.field_2).is_nan() && (next).is_nan());
                        self.field_2 = next;
                    }
                    {
                        if changed {
                            cx.notify();
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    }
                } else {
                    {
                        if changed {
                            cx.notify();
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    }
                }
            }
            VerdantNormalizedKnobCommand::Action26() => {
                if *&self.props.disabled {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantNormalizedKnobSignal::exactEntryRequested(VerdantNormalizedKnobData3 {
                        label: ::std::string::String::from((&self.props.label).as_str()),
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
            VerdantNormalizedKnobCommand::Action27(argument_0) => {
                let mut changed = false;
                {
                    let next = argument_0;
                    changed |= (self.field_4) != (next);
                    self.field_4 = next;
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
impl ::gpui::Render for VerdantNormalizedKnob {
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
        //Proto "text region" at "proto-ui-04/src/normalized-knob.proto.ts":5744-5769.
        let text_1 = ::gpui::SharedString::from(
            ::std::string::String::from((&self.props.label).as_str()),
        );
        {
            //Proto "div" at "proto-ui-04/src/normalized-knob.proto.ts":5720-5771.
            let mut node = ::gpui::div();
            if let ::core::option::Option::Some(appearance) = &self.appearance {
                appearance(&self.projection(), node.style());
            }
            node = node
                .child(
                    ::gpui::Text::new(
                        ("VerdantNormalizedKnob/1", cx.entity_id()).into(),
                        text_1,
                    ),
                );
            node
        }
    }
}
