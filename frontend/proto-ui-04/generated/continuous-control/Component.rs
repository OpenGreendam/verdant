///Proto "record" at "proto-ui-04/src/continuous-control.proto.ts":2435-2452.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantContinuousControlData0 {
    ///Proto "value" at "proto-ui-04/src/continuous-control.proto.ts":2437-2450.
    pub value: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantContinuousControlData0,
    right: &VerdantContinuousControlData0,
) -> ::core::primitive::bool {
    ((left.value).to_bits() != (right.value).to_bits())
        && !((left.value).is_nan() && (right.value).is_nan())
}
///Proto "record" at "proto-ui-04/src/continuous-control.proto.ts":2577-2611.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantContinuousControlData1 {
    ///Proto "initial" at "proto-ui-04/src/continuous-control.proto.ts":2594-2609.
    pub initial: ::core::primitive::f64,
    ///Proto "value" at "proto-ui-04/src/continuous-control.proto.ts":2579-2593.
    pub value: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_1(
    left: &VerdantContinuousControlData1,
    right: &VerdantContinuousControlData1,
) -> ::core::primitive::bool {
    ((left.initial).to_bits() != (right.initial).to_bits())
        && !((left.initial).is_nan() && (right.initial).is_nan())
        || ((left.value).to_bits() != (right.value).to_bits())
            && !((left.value).is_nan() && (right.value).is_nan())
}
///Proto "record" at "proto-ui-04/src/continuous-control.proto.ts":2665-2698.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantContinuousControlData2 {
    ///Proto "reason" at "proto-ui-04/src/continuous-control.proto.ts":2682-2696.
    pub reason: ::std::string::String,
    ///Proto "value" at "proto-ui-04/src/continuous-control.proto.ts":2667-2681.
    pub value: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_2(
    left: &VerdantContinuousControlData2,
    right: &VerdantContinuousControlData2,
) -> ::core::primitive::bool {
    (left.reason) != (right.reason)
        || ((left.value).to_bits() != (right.value).to_bits())
            && !((left.value).is_nan() && (right.value).is_nan())
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantContinuousControlProps {
    ///Proto "label" at "proto-ui-04/src/continuous-control.proto.ts":190-228.
    pub label: ::std::string::String,
    ///Proto "value" at "proto-ui-04/src/continuous-control.proto.ts":236-273.
    pub value: ::core::primitive::f64,
    ///Proto "min" at "proto-ui-04/src/continuous-control.proto.ts":281-316.
    pub min: ::core::primitive::f64,
    ///Proto "max" at "proto-ui-04/src/continuous-control.proto.ts":324-359.
    pub max: ::core::primitive::f64,
    ///Proto "defaultValue" at "proto-ui-04/src/continuous-control.proto.ts":367-411.
    pub defaultValue: ::core::primitive::f64,
    ///Proto "step" at "proto-ui-04/src/continuous-control.proto.ts":419-458.
    pub step: ::core::primitive::f64,
    ///Proto "fineStep" at "proto-ui-04/src/continuous-control.proto.ts":466-510.
    pub fineStep: ::core::primitive::f64,
    ///Proto "dragMode" at "proto-ui-04/src/continuous-control.proto.ts":518-567.
    pub dragMode: ::std::string::String,
    ///Proto "trackPress" at "proto-ui-04/src/continuous-control.proto.ts":575-622.
    pub trackPress: ::std::string::String,
    ///Proto "doubleAction" at "proto-ui-04/src/continuous-control.proto.ts":630-680.
    pub doubleAction: ::std::string::String,
    ///Proto "tapAction" at "proto-ui-04/src/continuous-control.proto.ts":688-734.
    pub tapAction: ::std::string::String,
    ///Proto "keyMode" at "proto-ui-04/src/continuous-control.proto.ts":742-788.
    pub keyMode: ::std::string::String,
    ///Proto "previewEcho" at "proto-ui-04/src/continuous-control.proto.ts":796-844.
    pub previewEcho: ::core::primitive::bool,
    ///Proto "disabled" at "proto-ui-04/src/continuous-control.proto.ts":852-897.
    pub disabled: ::core::primitive::bool,
    ///Proto "authority" at "proto-ui-04/src/continuous-control.proto.ts":905-947.
    pub authority: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantContinuousControlProps {
    pub fn new() -> Self {
        Self {
            label: ::std::string::String::from(""),
            value: ::core::primitive::f64::from_bits(0x0000000000000000_u64),
            min: ::core::primitive::f64::from_bits(0x0000000000000000_u64),
            max: ::core::primitive::f64::from_bits(0x3ff0000000000000_u64),
            defaultValue: ::core::primitive::f64::from_bits(0x0000000000000000_u64),
            step: ::core::primitive::f64::from_bits(0x3f847ae147ae147b_u64),
            fineStep: ::core::primitive::f64::from_bits(0x3f50624dd2f1a9fc_u64),
            dragMode: ::std::string::String::from("absolute"),
            trackPress: ::std::string::String::from("jump"),
            doubleAction: ::std::string::String::from("reset"),
            tapAction: ::std::string::String::from("none"),
            keyMode: ::std::string::String::from("scalar"),
            previewEcho: false,
            disabled: false,
            authority: ::std::string::String::from(""),
        }
    }
}
impl ::core::default::Default for VerdantContinuousControlProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantContinuousControlProjection {
    label: ::std::string::String,
    value: ::core::primitive::f64,
    min: ::core::primitive::f64,
    max: ::core::primitive::f64,
    defaultValue: ::core::primitive::f64,
    step: ::core::primitive::f64,
    fineStep: ::core::primitive::f64,
    disabled: ::core::primitive::bool,
    authority: ::std::string::String,
    phase: ::std::string::String,
    liveValue: ::core::primitive::f64,
    initialValue: ::core::primitive::f64,
    dragOrigin: ::core::primitive::f64,
    focused: ::core::primitive::bool,
    active: ::core::primitive::bool,
    dragging: ::core::primitive::bool,
}
#[allow(non_snake_case)]
impl VerdantContinuousControlProjection {
    ///Proto "label" at "proto-ui-04/src/continuous-control.proto.ts":1671-1709.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "value" at "proto-ui-04/src/continuous-control.proto.ts":1715-1753.
    pub fn value(&self) -> ::core::primitive::f64 {
        self.value
    }
    ///Proto "min" at "proto-ui-04/src/continuous-control.proto.ts":1759-1793.
    pub fn min(&self) -> ::core::primitive::f64 {
        self.min
    }
    ///Proto "max" at "proto-ui-04/src/continuous-control.proto.ts":1799-1833.
    pub fn max(&self) -> ::core::primitive::f64 {
        self.max
    }
    ///Proto "defaultValue" at "proto-ui-04/src/continuous-control.proto.ts":1839-1891.
    pub fn defaultValue(&self) -> ::core::primitive::f64 {
        self.defaultValue
    }
    ///Proto "step" at "proto-ui-04/src/continuous-control.proto.ts":1897-1933.
    pub fn step(&self) -> ::core::primitive::f64 {
        self.step
    }
    ///Proto "fineStep" at "proto-ui-04/src/continuous-control.proto.ts":1939-1983.
    pub fn fineStep(&self) -> ::core::primitive::f64 {
        self.fineStep
    }
    ///Proto "disabled" at "proto-ui-04/src/continuous-control.proto.ts":1989-2033.
    pub fn disabled(&self) -> ::core::primitive::bool {
        self.disabled
    }
    ///Proto "authority" at "proto-ui-04/src/continuous-control.proto.ts":2039-2085.
    pub fn authority(&self) -> &::core::primitive::str {
        self.authority.as_str()
    }
    ///Proto "phase" at "proto-ui-04/src/continuous-control.proto.ts":2091-2123.
    pub fn phase(&self) -> &::core::primitive::str {
        self.phase.as_str()
    }
    ///Proto "liveValue" at "proto-ui-04/src/continuous-control.proto.ts":2129-2169.
    pub fn liveValue(&self) -> ::core::primitive::f64 {
        self.liveValue
    }
    ///Proto "initialValue" at "proto-ui-04/src/continuous-control.proto.ts":2175-2221.
    pub fn initialValue(&self) -> ::core::primitive::f64 {
        self.initialValue
    }
    ///Proto "dragOrigin" at "proto-ui-04/src/continuous-control.proto.ts":2227-2269.
    pub fn dragOrigin(&self) -> ::core::primitive::f64 {
        self.dragOrigin
    }
    ///Proto "focused" at "proto-ui-04/src/continuous-control.proto.ts":2275-2311.
    pub fn focused(&self) -> ::core::primitive::bool {
        self.focused
    }
    ///Proto "active" at "proto-ui-04/src/continuous-control.proto.ts":2317-2351.
    pub fn active(&self) -> ::core::primitive::bool {
        self.active
    }
    ///Proto "dragging" at "proto-ui-04/src/continuous-control.proto.ts":2357-2395.
    pub fn dragging(&self) -> ::core::primitive::bool {
        self.dragging
    }
}
///Proto "VerdantContinuousControl" at "proto-ui-04/src/continuous-control.proto.ts":76-6274. Authored prototype "verdant-continuous-control".
#[allow(non_camel_case_types)]
pub struct VerdantContinuousControl {
    props: VerdantContinuousControlProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantContinuousControlProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    field_0: ::std::string::String,
    field_1: ::core::primitive::f64,
    field_2: ::core::primitive::f64,
    field_3: ::core::primitive::f64,
    field_4: ::core::primitive::bool,
    publication: ::proto_ui_gpui_support::PublicationQueue<
        VerdantContinuousControlCommand,
    >,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantContinuousControlSignal {
    ///Proto "started" at "proto-ui-04/src/continuous-control.proto.ts":2418-2464.
    started(VerdantContinuousControlData0),
    ///Proto "previewed" at "proto-ui-04/src/continuous-control.proto.ts":2488-2536.
    previewed(VerdantContinuousControlData0),
    ///Proto "committed" at "proto-ui-04/src/continuous-control.proto.ts":2560-2625.
    committed(VerdantContinuousControlData1),
    ///Proto "canceled" at "proto-ui-04/src/continuous-control.proto.ts":2648-2711.
    canceled(VerdantContinuousControlData2),
    ///Proto "activated" at "proto-ui-04/src/continuous-control.proto.ts":2735-2783.
    activated(VerdantContinuousControlData0),
    ///Proto "editRequested" at "proto-ui-04/src/continuous-control.proto.ts":2811-2863.
    editRequested(VerdantContinuousControlData0),
}
impl ::gpui::EventEmitter<VerdantContinuousControlSignal> for VerdantContinuousControl {}
impl ::gpui::EventEmitter<::proto_ui_gpui_support::SegmentFailure>
for VerdantContinuousControl {}
#[allow(non_camel_case_types)]
pub struct VerdantContinuousControlActions<'a, 'app> {
    owner: &'a mut VerdantContinuousControl,
    cx: &'a mut ::gpui::Context<'app, VerdantContinuousControl>,
}
#[allow(non_snake_case)]
impl VerdantContinuousControlActions<'_, '_> {
    ///Proto "begin" at "proto-ui-04/src/continuous-control.proto.ts":2884-3366.
    pub fn begin(
        &mut self,
        originValue: ::core::primitive::f64,
        immediateDrag: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (originValue, immediateDrag),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantContinuousControlCommand::Action21(
                            argument_0,
                            argument_1,
                        ),
                        cx,
                    )
            },
            |failure, cx| cx.emit(failure),
        )
    }
    ///Proto "preview" at "proto-ui-04/src/continuous-control.proto.ts":3389-3776.
    pub fn preview(
        &mut self,
        nextValue: ::core::primitive::f64,
        crossedThreshold: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextValue, crossedThreshold),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantContinuousControlCommand::Action22(
                            argument_0,
                            argument_1,
                        ),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "finish" at "proto-ui-04/src/continuous-control.proto.ts":3798-4422.
    pub fn finish(
        &mut self,
        finalValue: ::core::primitive::f64,
        crossedThreshold: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (finalValue, crossedThreshold),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantContinuousControlCommand::Action23(
                            argument_0,
                            argument_1,
                        ),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "commitDirect" at "proto-ui-04/src/continuous-control.proto.ts":4450-4725.
    pub fn commitDirect(
        &mut self,
        nextValue: ::core::primitive::f64,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextValue,),
            |view, cx, (argument_0,)| {
                view
                    .__pui_submit(
                        VerdantContinuousControlCommand::Action24(argument_0),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "cancel" at "proto-ui-04/src/continuous-control.proto.ts":4747-5049.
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
                view
                    .__pui_submit(
                        VerdantContinuousControlCommand::Action25(argument_0),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "syncExternalValue" at "proto-ui-04/src/continuous-control.proto.ts":5082-5261.
    pub fn syncExternalValue(
        &mut self,
        nextValue: ::core::primitive::f64,
        force: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextValue, force),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantContinuousControlCommand::Action26(
                            argument_0,
                            argument_1,
                        ),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "requestActivate" at "proto-ui-04/src/continuous-control.proto.ts":5292-5442.
    pub fn requestActivate(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantContinuousControlCommand::Action27(), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "requestEdit" at "proto-ui-04/src/continuous-control.proto.ts":5469-5619.
    pub fn requestEdit(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantContinuousControlCommand::Action28(), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "setFocused" at "proto-ui-04/src/continuous-control.proto.ts":5645-5746.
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
                view
                    .__pui_submit(
                        VerdantContinuousControlCommand::Action29(argument_0),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
}
#[allow(non_camel_case_types)]
enum VerdantContinuousControlCommand {
    Props(VerdantContinuousControlProps),
    Action21(::core::primitive::f64, ::core::primitive::bool),
    Action22(::core::primitive::f64, ::core::primitive::bool),
    Action23(::core::primitive::f64, ::core::primitive::bool),
    Action24(::core::primitive::f64),
    Action25(::std::string::String),
    Action26(::core::primitive::f64, ::core::primitive::bool),
    Action27(),
    Action28(),
    Action29(::core::primitive::bool),
}
#[allow(non_snake_case)]
impl VerdantContinuousControl {
    ///Proto "begin" at "proto-ui-04/src/continuous-control.proto.ts":2884-3366.
    #[allow(unused_variables)]
    fn __pui_f21_b0(
        argument_0: ::core::primitive::f64,
        argument_1: ::core::primitive::bool,
        input_p13: &::core::primitive::bool,
        input_p1: &::core::primitive::f64,
        pending_0: &mut ::proto_ui_gpui_support::PendingWrite<'_, ::std::string::String>,
        pending_1: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::f64,
        >,
        pending_2: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::f64,
        >,
        pending_3: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::f64,
        >,
        pending_4: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        signals: &mut ::std::vec::Vec<VerdantContinuousControlSignal>,
    ) -> ::core::result::Result<(), ::proto_ui_gpui_support::SegmentFailure> {
        let local_2: ::std::string::String;
        if *input_p13 {
            return ::core::result::Result::Ok(());
        }
        let local_3: ::core::primitive::f64 = *input_p1;
        if argument_1 {
            local_2 = ::std::string::String::from("dragging");
        } else {
            local_2 = ::std::string::String::from("armed");
        }
        {
            let next = ::std::string::String::from((local_2).as_str());
            pending_0.write(next);
        }
        {
            let next = local_3;
            pending_2.write(next);
        }
        {
            let next = argument_0;
            pending_3.write(next);
        }
        {
            let next = argument_0;
            pending_1.write(next);
        }
        signals
            .push(
                VerdantContinuousControlSignal::started(VerdantContinuousControlData0 {
                    value: local_3,
                }),
            );
        if argument_1 {
            signals
                .push(
                    VerdantContinuousControlSignal::previewed(VerdantContinuousControlData0 {
                        value: argument_0,
                    }),
                );
            ::core::result::Result::Ok(())
        } else {
            ::core::result::Result::Ok(())
        }
    }
    pub fn new(props: VerdantContinuousControlProps) -> Self {
        let field_0 = ::std::string::String::from("idle");
        let field_1 = *&props.value;
        let field_2 = *&props.value;
        let field_3 = *&props.value;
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
            &VerdantContinuousControlProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantContinuousControlProjection {
        VerdantContinuousControlProjection {
            label: ::std::string::String::from((&self.props.label).as_str()),
            value: *&self.props.value,
            min: *&self.props.min,
            max: *&self.props.max,
            defaultValue: *&self.props.defaultValue,
            step: *&self.props.step,
            fineStep: *&self.props.fineStep,
            disabled: *&self.props.disabled,
            authority: ::std::string::String::from((&self.props.authority).as_str()),
            phase: ::std::string::String::from((&self.field_0).as_str()),
            liveValue: *&self.field_1,
            initialValue: *&self.field_2,
            dragOrigin: *&self.field_3,
            focused: *&self.field_4,
            active: !(((&self.field_0).as_str()) == ("idle")),
            dragging: ((&self.field_0).as_str()) == ("dragging"),
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantContinuousControlProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantContinuousControlCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantContinuousControlProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.label) != (props.label)
            || ((self.props.value).to_bits() != (props.value).to_bits())
                && !((self.props.value).is_nan() && (props.value).is_nan())
            || ((self.props.min).to_bits() != (props.min).to_bits())
                && !((self.props.min).is_nan() && (props.min).is_nan())
            || ((self.props.max).to_bits() != (props.max).to_bits())
                && !((self.props.max).is_nan() && (props.max).is_nan())
            || ((self.props.defaultValue).to_bits() != (props.defaultValue).to_bits())
                && !((self.props.defaultValue).is_nan() && (props.defaultValue).is_nan())
            || ((self.props.step).to_bits() != (props.step).to_bits())
                && !((self.props.step).is_nan() && (props.step).is_nan())
            || ((self.props.fineStep).to_bits() != (props.fineStep).to_bits())
                && !((self.props.fineStep).is_nan() && (props.fineStep).is_nan())
            || (self.props.disabled) != (props.disabled)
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
    ) -> VerdantContinuousControlActions<'a, 'app> {
        VerdantContinuousControlActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantContinuousControlCommand,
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
            if let ::proto_ui_gpui_support::ActionOutcome::Failed(failure) = self
                .__pui_run(command, cx)
            {
                cx.emit(failure);
                self.publication.after_effects(cx, Self::__pui_resume);
            }
        }
    }
    fn __pui_run(
        &mut self,
        command: VerdantContinuousControlCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantContinuousControlCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantContinuousControlCommand::Action21(argument_0, argument_1) => {
                let mut pending_0 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_0,
                );
                let mut pending_1 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_1,
                );
                let mut pending_2 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_2,
                );
                let mut pending_3 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_3,
                );
                let mut pending_4 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_4,
                );
                let mut signals = ::std::vec::Vec::new();
                if let ::core::result::Result::Err(failure) = Self::__pui_f21_b0(
                    argument_0,
                    argument_1,
                    &self.props.disabled,
                    &self.props.value,
                    &mut pending_0,
                    &mut pending_1,
                    &mut pending_2,
                    &mut pending_3,
                    &mut pending_4,
                    &mut signals,
                ) {
                    return ::proto_ui_gpui_support::ActionOutcome::Failed(failure);
                }
                let mut changed = false;
                if let ::core::option::Option::Some(next) = pending_0.finish() {
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                if let ::core::option::Option::Some(next) = pending_1.finish() {
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                if let ::core::option::Option::Some(next) = pending_2.finish() {
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                if let ::core::option::Option::Some(next) = pending_3.finish() {
                    changed
                        |= ((self.field_3).to_bits() != (next).to_bits())
                            && !((self.field_3).is_nan() && (next).is_nan());
                    self.field_3 = next;
                }
                if let ::core::option::Option::Some(next) = pending_4.finish() {
                    changed |= (self.field_4) != (next);
                    self.field_4 = next;
                }
                if changed || !signals.is_empty() {
                    ::proto_ui_gpui_support::publish_action(
                        cx,
                        |cx| {
                            if changed {
                                cx.notify();
                            }
                            for signal in signals {
                                cx.emit(signal);
                            }
                            &mut self.publication
                        },
                        Self::__pui_resume,
                    );
                }
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantContinuousControlCommand::Action22(argument_0, argument_1) => {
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
                    let signal = VerdantContinuousControlSignal::previewed(VerdantContinuousControlData0 {
                        value: argument_0,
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
            VerdantContinuousControlCommand::Action23(argument_0, argument_1) => {
                let mut changed = false;
                let local_2: ::core::primitive::bool;
                let local_3: ::core::primitive::bool;
                let local_4: ::std::string::String = ::std::string::String::from(
                    (&self.field_0).as_str(),
                );
                let local_5: ::core::primitive::f64 = *&self.field_2;
                if ((local_4).as_str()) == ("dragging") {
                    local_3 = true;
                } else {
                    if ((local_4).as_str()) == ("armed") {
                        local_2 = argument_1;
                    } else {
                        local_2 = false;
                    }
                    local_3 = local_2;
                }
                let local_6: ::core::primitive::bool = local_3;
                {
                    let next = ::std::string::String::from("idle");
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
                if local_6 {
                    {
                        let signal = VerdantContinuousControlSignal::committed(VerdantContinuousControlData1 {
                            value: argument_0,
                            initial: local_5,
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
                    if ((&self.props.tapAction).as_str()) == ("edit") {
                        {
                            let signal = VerdantContinuousControlSignal::editRequested(VerdantContinuousControlData0 {
                                value: local_5,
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
                            let signal = VerdantContinuousControlSignal::canceled(VerdantContinuousControlData2 {
                                value: local_5,
                                reason: ::std::string::String::from("tap-cancel"),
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
            }
            VerdantContinuousControlCommand::Action24(argument_0) => {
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
                let local_1: ::core::primitive::f64 = *&self.props.value;
                {
                    let next = ::std::string::String::from("idle");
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
                    let signal = VerdantContinuousControlSignal::committed(VerdantContinuousControlData1 {
                        value: argument_0,
                        initial: local_1,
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
            VerdantContinuousControlCommand::Action25(argument_0) => {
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
                    let next = local_2;
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                if local_1 {
                    {
                        let signal = VerdantContinuousControlSignal::canceled(VerdantContinuousControlData2 {
                            value: local_2,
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
            VerdantContinuousControlCommand::Action26(argument_0, argument_1) => {
                let mut changed = false;
                let local_2: ::core::primitive::bool;
                if ((&self.field_0).as_str()) == ("idle") {
                    local_2 = true;
                } else {
                    local_2 = argument_1;
                }
                if local_2 {
                    {
                        let next = argument_0;
                        changed
                            |= ((self.field_1).to_bits() != (next).to_bits())
                                && !((self.field_1).is_nan() && (next).is_nan());
                        self.field_1 = next;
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
            VerdantContinuousControlCommand::Action27() => {
                if *&self.props.disabled {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantContinuousControlSignal::activated(VerdantContinuousControlData0 {
                        value: *&self.props.value,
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
            VerdantContinuousControlCommand::Action28() => {
                if *&self.props.disabled {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantContinuousControlSignal::editRequested(VerdantContinuousControlData0 {
                        value: *&self.props.value,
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
            VerdantContinuousControlCommand::Action29(argument_0) => {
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
impl ::gpui::Render for VerdantContinuousControl {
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
        //Proto "text region" at "proto-ui-04/src/continuous-control.proto.ts":6238-6263.
        let text_1 = ::gpui::SharedString::from(
            ::std::string::String::from((&self.props.label).as_str()),
        );
        {
            //Proto "div" at "proto-ui-04/src/continuous-control.proto.ts":6214-6265.
            let mut node = ::gpui::div();
            if let ::core::option::Option::Some(appearance) = &self.appearance {
                appearance(&self.projection(), node.style());
            }
            node = node
                .child(
                    ::gpui::Text::new(
                        ("VerdantContinuousControl/1", cx.entity_id()).into(),
                        text_1,
                    ),
                );
            node
        }
    }
}
