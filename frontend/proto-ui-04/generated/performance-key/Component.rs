///Proto "record" at "proto-ui-04/src/performance-key.proto.ts":1888-1928.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantPerformanceKeyData0 {
    ///Proto "generation" at "proto-ui-04/src/performance-key.proto.ts":1908-1926.
    pub generation: ::core::primitive::f64,
    ///Proto "pressed" at "proto-ui-04/src/performance-key.proto.ts":1890-1907.
    pub pressed: ::core::primitive::bool,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantPerformanceKeyData0,
    right: &VerdantPerformanceKeyData0,
) -> ::core::primitive::bool {
    ((left.generation).to_bits() != (right.generation).to_bits())
        && !((left.generation).is_nan() && (right.generation).is_nan())
        || (left.pressed) != (right.pressed)
}
///Proto "record" at "proto-ui-04/src/performance-key.proto.ts":2009-2025.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantPerformanceKeyData1 {
    ///Proto "note" at "proto-ui-04/src/performance-key.proto.ts":2011-2023.
    pub note: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_1(
    left: &VerdantPerformanceKeyData1,
    right: &VerdantPerformanceKeyData1,
) -> ::core::primitive::bool {
    ((left.note).to_bits() != (right.note).to_bits())
        && !((left.note).is_nan() && (right.note).is_nan())
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantPerformanceKeyProps {
    ///Proto "scope" at "proto-ui-04/src/performance-key.proto.ts":187-225.
    pub scope: ::std::string::String,
    ///Proto "note" at "proto-ui-04/src/performance-key.proto.ts":233-270.
    pub note: ::core::primitive::f64,
    ///Proto "label" at "proto-ui-04/src/performance-key.proto.ts":278-316.
    pub label: ::std::string::String,
    ///Proto "disabled" at "proto-ui-04/src/performance-key.proto.ts":324-369.
    pub disabled: ::core::primitive::bool,
    ///Proto "momentary" at "proto-ui-04/src/performance-key.proto.ts":377-423.
    pub momentary: ::core::primitive::bool,
    ///Proto "authority" at "proto-ui-04/src/performance-key.proto.ts":431-473.
    pub authority: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantPerformanceKeyProps {
    pub fn new() -> Self {
        Self {
            scope: ::std::string::String::from(""),
            note: ::core::primitive::f64::from_bits(0x404e000000000000_u64),
            label: ::std::string::String::from(""),
            disabled: false,
            momentary: false,
            authority: ::std::string::String::from(""),
        }
    }
}
impl ::core::default::Default for VerdantPerformanceKeyProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantPerformanceKeyProjection {
    scope: ::std::string::String,
    note: ::core::primitive::f64,
    label: ::std::string::String,
    disabled: ::core::primitive::bool,
    momentary: ::core::primitive::bool,
    authority: ::std::string::String,
    direct: ::core::primitive::bool,
    touchActive: ::core::primitive::bool,
    typing: ::core::primitive::bool,
    latched: ::core::primitive::bool,
    pressed: ::core::primitive::bool,
    effectivePressed: ::core::primitive::bool,
    deliveryGen: ::core::primitive::f64,
}
#[allow(non_snake_case)]
impl VerdantPerformanceKeyProjection {
    ///Proto "scope" at "proto-ui-04/src/performance-key.proto.ts":1239-1277.
    pub fn scope(&self) -> &::core::primitive::str {
        self.scope.as_str()
    }
    ///Proto "note" at "proto-ui-04/src/performance-key.proto.ts":1283-1319.
    pub fn note(&self) -> ::core::primitive::f64 {
        self.note
    }
    ///Proto "label" at "proto-ui-04/src/performance-key.proto.ts":1325-1363.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "disabled" at "proto-ui-04/src/performance-key.proto.ts":1369-1413.
    pub fn disabled(&self) -> ::core::primitive::bool {
        self.disabled
    }
    ///Proto "momentary" at "proto-ui-04/src/performance-key.proto.ts":1419-1465.
    pub fn momentary(&self) -> ::core::primitive::bool {
        self.momentary
    }
    ///Proto "authority" at "proto-ui-04/src/performance-key.proto.ts":1471-1517.
    pub fn authority(&self) -> &::core::primitive::str {
        self.authority.as_str()
    }
    ///Proto "direct" at "proto-ui-04/src/performance-key.proto.ts":1523-1557.
    pub fn direct(&self) -> ::core::primitive::bool {
        self.direct
    }
    ///Proto "touchActive" at "proto-ui-04/src/performance-key.proto.ts":1563-1607.
    pub fn touchActive(&self) -> ::core::primitive::bool {
        self.touchActive
    }
    ///Proto "typing" at "proto-ui-04/src/performance-key.proto.ts":1613-1647.
    pub fn typing(&self) -> ::core::primitive::bool {
        self.typing
    }
    ///Proto "latched" at "proto-ui-04/src/performance-key.proto.ts":1653-1689.
    pub fn latched(&self) -> ::core::primitive::bool {
        self.latched
    }
    ///Proto "pressed" at "proto-ui-04/src/performance-key.proto.ts":1695-1731.
    pub fn pressed(&self) -> ::core::primitive::bool {
        self.pressed
    }
    ///Proto "effectivePressed" at "proto-ui-04/src/performance-key.proto.ts":1737-1791.
    pub fn effectivePressed(&self) -> ::core::primitive::bool {
        self.effectivePressed
    }
    ///Proto "deliveryGen" at "proto-ui-04/src/performance-key.proto.ts":1797-1841.
    pub fn deliveryGen(&self) -> ::core::primitive::f64 {
        self.deliveryGen
    }
}
///Proto "VerdantPerformanceKey" at "proto-ui-04/src/performance-key.proto.ts":76-5906. Authored prototype "verdant-performance-key".
#[allow(non_camel_case_types)]
pub struct VerdantPerformanceKey {
    props: VerdantPerformanceKeyProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantPerformanceKeyProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    field_0: ::core::primitive::bool,
    field_1: ::core::primitive::bool,
    field_2: ::core::primitive::bool,
    field_3: ::core::primitive::bool,
    field_4: ::core::primitive::bool,
    field_5: ::core::primitive::f64,
    publication: ::proto_ui_gpui_support::PublicationQueue<VerdantPerformanceKeyCommand>,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantPerformanceKeySignal {
    ///Proto "pressedChanged" at "proto-ui-04/src/performance-key.proto.ts":1871-1959.
    pressedChanged(VerdantPerformanceKeyData0),
    ///Proto "momentaryTriggered" at "proto-ui-04/src/performance-key.proto.ts":1992-2048.
    momentaryTriggered(VerdantPerformanceKeyData1),
}
impl ::gpui::EventEmitter<VerdantPerformanceKeySignal> for VerdantPerformanceKey {}
impl ::gpui::EventEmitter<::proto_ui_gpui_support::SegmentFailure>
for VerdantPerformanceKey {}
#[allow(non_camel_case_types)]
pub struct VerdantPerformanceKeyActions<'a, 'app> {
    owner: &'a mut VerdantPerformanceKey,
    cx: &'a mut ::gpui::Context<'app, VerdantPerformanceKey>,
}
#[allow(non_snake_case)]
impl VerdantPerformanceKeyActions<'_, '_> {
    ///Proto "syncPressed" at "proto-ui-04/src/performance-key.proto.ts":2075-2493.
    pub fn syncPressed(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantPerformanceKeyCommand::Action20(), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "setDirect" at "proto-ui-04/src/performance-key.proto.ts":2518-3141.
    pub fn setDirect(
        &mut self,
        down: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (down,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantPerformanceKeyCommand::Action21(argument_0), cx)
            },
            |failure, cx| cx.emit(failure),
        )
    }
    ///Proto "setTouch" at "proto-ui-04/src/performance-key.proto.ts":3165-3672.
    pub fn setTouch(
        &mut self,
        active: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (active,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantPerformanceKeyCommand::Action22(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "setTyping" at "proto-ui-04/src/performance-key.proto.ts":3697-4365.
    pub fn setTyping(
        &mut self,
        down: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (down,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantPerformanceKeyCommand::Action23(argument_0), cx)
            },
            |failure, cx| cx.emit(failure),
        )
    }
    ///Proto "activateToggle" at "proto-ui-04/src/performance-key.proto.ts":4395-5067.
    pub fn activateToggle(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantPerformanceKeyCommand::Action24(), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "cancel" at "proto-ui-04/src/performance-key.proto.ts":5089-5476.
    pub fn cancel(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantPerformanceKeyCommand::Action25(), cx)
            },
            |_, _| {},
        )
    }
}
#[allow(non_camel_case_types)]
enum VerdantPerformanceKeyCommand {
    Props(VerdantPerformanceKeyProps),
    Action20(),
    Action21(::core::primitive::bool),
    Action22(::core::primitive::bool),
    Action23(::core::primitive::bool),
    Action24(),
    Action25(),
}
#[allow(non_snake_case)]
impl VerdantPerformanceKey {
    ///Proto "effectivePressed" at "proto-ui-04/src/performance-key.proto.ts":1043-1232.
    #[allow(unused_variables)]
    fn __pui_f19_b0(
        input_p3: &::core::primitive::bool,
        input_f0: &::core::primitive::bool,
        input_f1: &::core::primitive::bool,
        input_f2: &::core::primitive::bool,
        input_f3: &::core::primitive::bool,
    ) -> ::core::primitive::bool {
        let local_0: ::core::primitive::bool;
        let local_1: ::core::primitive::bool;
        let local_2: ::core::primitive::bool;
        let local_3: ::core::primitive::bool;
        if !(*input_p3) {
            if *input_f0 {
                local_0 = true;
            } else {
                local_0 = *input_f1;
            }
            if local_0 {
                local_1 = true;
            } else {
                local_1 = *input_f2;
            }
            if local_1 {
                local_2 = true;
            } else {
                local_2 = *input_f3;
            }
            local_3 = local_2;
        } else {
            local_3 = false;
        }
        local_3
    }
    ///Proto "setDirect" at "proto-ui-04/src/performance-key.proto.ts":2518-3141.
    #[allow(unused_variables)]
    fn __pui_f21_b0(
        argument_0: ::core::primitive::bool,
        input_p3: &::core::primitive::bool,
        input_p4: &::core::primitive::bool,
        input_p1: &::core::primitive::f64,
        pending_0: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_1: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_2: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_3: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_4: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_5: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::f64,
        >,
        signals: &mut ::std::vec::Vec<VerdantPerformanceKeySignal>,
    ) -> ::core::result::Result<(), ::proto_ui_gpui_support::SegmentFailure> {
        let local_1: ::core::primitive::bool;
        let local_2: ::core::primitive::bool;
        let local_3: ::core::primitive::bool;
        let local_4: ::core::primitive::bool;
        let local_5: ::core::primitive::bool;
        let local_6: ::core::primitive::bool;
        if argument_0 {
            local_1 = *input_p3;
        } else {
            local_1 = false;
        }
        if local_1 {
            return ::core::result::Result::Ok(());
        }
        {
            let next = argument_0;
            pending_0.write(next);
        }
        if !(*input_p3) {
            if argument_0 {
                local_2 = true;
            } else {
                local_2 = *pending_1.read();
            }
            if local_2 {
                local_3 = true;
            } else {
                local_3 = *pending_2.read();
            }
            if local_3 {
                local_4 = true;
            } else {
                local_4 = *pending_3.read();
            }
            local_5 = local_4;
        } else {
            local_5 = false;
        }
        let local_7: ::core::primitive::bool = local_5;
        if !((local_7) == (*pending_4.read())) {
            let local_8: ::core::primitive::f64 = (*pending_5.read())
                + (::core::primitive::f64::from_bits(0x3ff0000000000000_u64));
            {
                let next = local_7;
                pending_4.write(next);
            }
            {
                let next = local_8;
                pending_5.write(next);
            }
            signals
                .push(
                    VerdantPerformanceKeySignal::pressedChanged(VerdantPerformanceKeyData0 {
                        pressed: local_7,
                        generation: local_8,
                    }),
                );
        }
        if argument_0 {
            local_6 = *input_p4;
        } else {
            local_6 = false;
        }
        if local_6 {
            signals
                .push(
                    VerdantPerformanceKeySignal::momentaryTriggered(VerdantPerformanceKeyData1 {
                        note: *input_p1,
                    }),
                );
            ::core::result::Result::Ok(())
        } else {
            ::core::result::Result::Ok(())
        }
    }
    ///Proto "setTyping" at "proto-ui-04/src/performance-key.proto.ts":3697-4365.
    #[allow(unused_variables)]
    fn __pui_f23_b0(
        argument_0: ::core::primitive::bool,
        input_p3: &::core::primitive::bool,
        input_p4: &::core::primitive::bool,
        input_p1: &::core::primitive::f64,
        pending_0: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_1: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_2: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_3: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_4: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_5: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::f64,
        >,
        signals: &mut ::std::vec::Vec<VerdantPerformanceKeySignal>,
    ) -> ::core::result::Result<(), ::proto_ui_gpui_support::SegmentFailure> {
        let local_1: ::core::primitive::bool;
        let local_2: ::core::primitive::bool;
        let local_3: ::core::primitive::bool;
        let local_4: ::core::primitive::bool;
        let local_5: ::core::primitive::bool;
        let local_6: ::core::primitive::bool;
        if *input_p3 {
            return ::core::result::Result::Ok(());
        }
        let local_7: ::core::primitive::bool = *pending_2.read();
        {
            let next = argument_0;
            pending_2.write(next);
        }
        if !(*input_p3) {
            if *pending_0.read() {
                local_1 = true;
            } else {
                local_1 = *pending_1.read();
            }
            if local_1 {
                local_2 = true;
            } else {
                local_2 = argument_0;
            }
            if local_2 {
                local_3 = true;
            } else {
                local_3 = *pending_3.read();
            }
            local_4 = local_3;
        } else {
            local_4 = false;
        }
        let local_8: ::core::primitive::bool = local_4;
        if !((local_8) == (*pending_4.read())) {
            let local_9: ::core::primitive::f64 = (*pending_5.read())
                + (::core::primitive::f64::from_bits(0x3ff0000000000000_u64));
            {
                let next = local_8;
                pending_4.write(next);
            }
            {
                let next = local_9;
                pending_5.write(next);
            }
            signals
                .push(
                    VerdantPerformanceKeySignal::pressedChanged(VerdantPerformanceKeyData0 {
                        pressed: local_8,
                        generation: local_9,
                    }),
                );
        }
        if argument_0 {
            local_5 = *input_p4;
        } else {
            local_5 = false;
        }
        if local_5 {
            local_6 = !(local_7);
        } else {
            local_6 = false;
        }
        if local_6 {
            signals
                .push(
                    VerdantPerformanceKeySignal::momentaryTriggered(VerdantPerformanceKeyData1 {
                        note: *input_p1,
                    }),
                );
            ::core::result::Result::Ok(())
        } else {
            ::core::result::Result::Ok(())
        }
    }
    pub fn new(props: VerdantPerformanceKeyProps) -> Self {
        let field_0 = false;
        let field_1 = false;
        let field_2 = false;
        let field_3 = false;
        let field_4 = false;
        let field_5 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        Self {
            props,
            appearance: ::core::option::Option::None,
            field_0,
            field_1,
            field_2,
            field_3,
            field_4,
            field_5,
            publication: ::core::default::Default::default(),
        }
    }
    pub fn with_appearance(
        mut self,
        style: impl ::core::ops::Fn(
            &VerdantPerformanceKeyProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantPerformanceKeyProjection {
        VerdantPerformanceKeyProjection {
            scope: ::std::string::String::from((&self.props.scope).as_str()),
            note: *&self.props.note,
            label: ::std::string::String::from((&self.props.label).as_str()),
            disabled: *&self.props.disabled,
            momentary: *&self.props.momentary,
            authority: ::std::string::String::from((&self.props.authority).as_str()),
            direct: *&self.field_0,
            touchActive: *&self.field_1,
            typing: *&self.field_2,
            latched: *&self.field_3,
            pressed: *&self.field_4,
            effectivePressed: Self::__pui_f19_b0(
                &self.props.disabled,
                &self.field_0,
                &self.field_1,
                &self.field_2,
                &self.field_3,
            ),
            deliveryGen: *&self.field_5,
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantPerformanceKeyProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantPerformanceKeyCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantPerformanceKeyProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.scope) != (props.scope)
            || ((self.props.note).to_bits() != (props.note).to_bits())
                && !((self.props.note).is_nan() && (props.note).is_nan())
            || (self.props.label) != (props.label)
            || (self.props.disabled) != (props.disabled)
            || (self.props.momentary) != (props.momentary)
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
    ) -> VerdantPerformanceKeyActions<'a, 'app> {
        VerdantPerformanceKeyActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantPerformanceKeyCommand,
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
        command: VerdantPerformanceKeyCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantPerformanceKeyCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantPerformanceKeyCommand::Action20() => {
                let mut changed = false;
                let local_0: ::core::primitive::bool;
                let local_1: ::core::primitive::bool;
                let local_2: ::core::primitive::bool;
                let local_3: ::core::primitive::bool;
                if !(*&self.props.disabled) {
                    if *&self.field_0 {
                        local_0 = true;
                    } else {
                        local_0 = *&self.field_1;
                    }
                    if local_0 {
                        local_1 = true;
                    } else {
                        local_1 = *&self.field_2;
                    }
                    if local_1 {
                        local_2 = true;
                    } else {
                        local_2 = *&self.field_3;
                    }
                    local_3 = local_2;
                } else {
                    local_3 = false;
                }
                let local_4: ::core::primitive::bool = local_3;
                if !((local_4) == (*&self.field_4)) {
                    let local_5: ::core::primitive::f64 = (*&self.field_5)
                        + (::core::primitive::f64::from_bits(0x3ff0000000000000_u64));
                    {
                        let next = local_4;
                        changed |= (self.field_4) != (next);
                        self.field_4 = next;
                    }
                    {
                        let next = local_5;
                        changed
                            |= ((self.field_5).to_bits() != (next).to_bits())
                                && !((self.field_5).is_nan() && (next).is_nan());
                        self.field_5 = next;
                    }
                    {
                        let signal = VerdantPerformanceKeySignal::pressedChanged(VerdantPerformanceKeyData0 {
                            pressed: local_4,
                            generation: local_5,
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
            VerdantPerformanceKeyCommand::Action21(argument_0) => {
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
                let mut pending_5 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_5,
                );
                let mut signals = ::std::vec::Vec::new();
                if let ::core::result::Result::Err(failure) = Self::__pui_f21_b0(
                    argument_0,
                    &self.props.disabled,
                    &self.props.momentary,
                    &self.props.note,
                    &mut pending_0,
                    &mut pending_1,
                    &mut pending_2,
                    &mut pending_3,
                    &mut pending_4,
                    &mut pending_5,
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
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                if let ::core::option::Option::Some(next) = pending_2.finish() {
                    changed |= (self.field_2) != (next);
                    self.field_2 = next;
                }
                if let ::core::option::Option::Some(next) = pending_3.finish() {
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                if let ::core::option::Option::Some(next) = pending_4.finish() {
                    changed |= (self.field_4) != (next);
                    self.field_4 = next;
                }
                if let ::core::option::Option::Some(next) = pending_5.finish() {
                    changed
                        |= ((self.field_5).to_bits() != (next).to_bits())
                            && !((self.field_5).is_nan() && (next).is_nan());
                    self.field_5 = next;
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
            VerdantPerformanceKeyCommand::Action22(argument_0) => {
                let mut changed = false;
                let local_1: ::core::primitive::bool;
                let local_2: ::core::primitive::bool;
                let local_3: ::core::primitive::bool;
                let local_4: ::core::primitive::bool;
                let local_5: ::core::primitive::bool;
                if argument_0 {
                    local_1 = *&self.props.disabled;
                } else {
                    local_1 = false;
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
                {
                    let next = argument_0;
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                if !(*&self.props.disabled) {
                    if *&self.field_0 {
                        local_2 = true;
                    } else {
                        local_2 = argument_0;
                    }
                    if local_2 {
                        local_3 = true;
                    } else {
                        local_3 = *&self.field_2;
                    }
                    if local_3 {
                        local_4 = true;
                    } else {
                        local_4 = *&self.field_3;
                    }
                    local_5 = local_4;
                } else {
                    local_5 = false;
                }
                let local_6: ::core::primitive::bool = local_5;
                if !((local_6) == (*&self.field_4)) {
                    let local_7: ::core::primitive::f64 = (*&self.field_5)
                        + (::core::primitive::f64::from_bits(0x3ff0000000000000_u64));
                    {
                        let next = local_6;
                        changed |= (self.field_4) != (next);
                        self.field_4 = next;
                    }
                    {
                        let next = local_7;
                        changed
                            |= ((self.field_5).to_bits() != (next).to_bits())
                                && !((self.field_5).is_nan() && (next).is_nan());
                        self.field_5 = next;
                    }
                    {
                        let signal = VerdantPerformanceKeySignal::pressedChanged(VerdantPerformanceKeyData0 {
                            pressed: local_6,
                            generation: local_7,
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
            VerdantPerformanceKeyCommand::Action23(argument_0) => {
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
                let mut pending_5 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_5,
                );
                let mut signals = ::std::vec::Vec::new();
                if let ::core::result::Result::Err(failure) = Self::__pui_f23_b0(
                    argument_0,
                    &self.props.disabled,
                    &self.props.momentary,
                    &self.props.note,
                    &mut pending_0,
                    &mut pending_1,
                    &mut pending_2,
                    &mut pending_3,
                    &mut pending_4,
                    &mut pending_5,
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
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                if let ::core::option::Option::Some(next) = pending_2.finish() {
                    changed |= (self.field_2) != (next);
                    self.field_2 = next;
                }
                if let ::core::option::Option::Some(next) = pending_3.finish() {
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                if let ::core::option::Option::Some(next) = pending_4.finish() {
                    changed |= (self.field_4) != (next);
                    self.field_4 = next;
                }
                if let ::core::option::Option::Some(next) = pending_5.finish() {
                    changed
                        |= ((self.field_5).to_bits() != (next).to_bits())
                            && !((self.field_5).is_nan() && (next).is_nan());
                    self.field_5 = next;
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
            VerdantPerformanceKeyCommand::Action24() => {
                let mut changed = false;
                let local_0: ::core::primitive::bool;
                let local_1: ::core::primitive::bool;
                let local_2: ::core::primitive::bool;
                let local_3: ::core::primitive::bool;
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
                if *&self.props.momentary {
                    return {
                        let signal = VerdantPerformanceKeySignal::momentaryTriggered(VerdantPerformanceKeyData1 {
                            note: *&self.props.note,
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
                    };
                }
                let local_4: ::core::primitive::bool = !(*&self.field_3);
                {
                    let next = local_4;
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                if !(*&self.props.disabled) {
                    if *&self.field_0 {
                        local_0 = true;
                    } else {
                        local_0 = *&self.field_1;
                    }
                    if local_0 {
                        local_1 = true;
                    } else {
                        local_1 = *&self.field_2;
                    }
                    if local_1 {
                        local_2 = true;
                    } else {
                        local_2 = local_4;
                    }
                    local_3 = local_2;
                } else {
                    local_3 = false;
                }
                let local_5: ::core::primitive::bool = local_3;
                if !((local_5) == (*&self.field_4)) {
                    let local_6: ::core::primitive::f64 = (*&self.field_5)
                        + (::core::primitive::f64::from_bits(0x3ff0000000000000_u64));
                    {
                        let next = local_5;
                        changed |= (self.field_4) != (next);
                        self.field_4 = next;
                    }
                    {
                        let next = local_6;
                        changed
                            |= ((self.field_5).to_bits() != (next).to_bits())
                                && !((self.field_5).is_nan() && (next).is_nan());
                        self.field_5 = next;
                    }
                    {
                        let signal = VerdantPerformanceKeySignal::pressedChanged(VerdantPerformanceKeyData0 {
                            pressed: local_5,
                            generation: local_6,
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
            VerdantPerformanceKeyCommand::Action25() => {
                let mut changed = false;
                {
                    let next = false;
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    let next = false;
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                {
                    let next = false;
                    changed |= (self.field_2) != (next);
                    self.field_2 = next;
                }
                {
                    let next = false;
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                if *&self.field_4 {
                    let local_0: ::core::primitive::f64 = (*&self.field_5)
                        + (::core::primitive::f64::from_bits(0x3ff0000000000000_u64));
                    {
                        let next = false;
                        changed |= (self.field_4) != (next);
                        self.field_4 = next;
                    }
                    {
                        let next = local_0;
                        changed
                            |= ((self.field_5).to_bits() != (next).to_bits())
                                && !((self.field_5).is_nan() && (next).is_nan());
                        self.field_5 = next;
                    }
                    {
                        let signal = VerdantPerformanceKeySignal::pressedChanged(VerdantPerformanceKeyData0 {
                            pressed: false,
                            generation: local_0,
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
        }
    }
}
impl ::gpui::Render for VerdantPerformanceKey {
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
        //Proto "text region" at "proto-ui-04/src/performance-key.proto.ts":5870-5895.
        let text_1 = ::gpui::SharedString::from(
            ::std::string::String::from((&self.props.label).as_str()),
        );
        {
            //Proto "button" at "proto-ui-04/src/performance-key.proto.ts":5843-5897.
            let mut node = ::gpui::div()
                .id(("VerdantPerformanceKey", cx.entity_id()))
                .role(::gpui::Role::Button);
            node = node.aria_label(text_1.clone());
            if let ::core::option::Option::Some(appearance) = &self.appearance {
                appearance(&self.projection(), node.style());
            }
            node = node.tab_index(0);
            node = node
                .on_click(
                    cx
                        .listener(|view, _: &::gpui::ClickEvent, _, cx| {
                            ::proto_ui_gpui_support::dispatch_action(
                                !view.publication.is_publishing(),
                                view,
                                cx,
                                (),
                                |view, cx, ()| {
                                    view
                                        .__pui_submit(VerdantPerformanceKeyCommand::Action24(), cx)
                                },
                                |_, _| {},
                            );
                        }),
                );
            node = node.child(text_1);
            node
        }
    }
}
