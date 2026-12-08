///Proto "record" at "proto-ui-04/src/overlay-control.proto.ts":1939-1960.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantOverlayControlData0 {
    ///Proto "authority" at "proto-ui-04/src/overlay-control.proto.ts":1941-1958.
    pub authority: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantOverlayControlData0,
    right: &VerdantOverlayControlData0,
) -> ::core::primitive::bool {
    (left.authority) != (right.authority)
}
///Proto "record" at "proto-ui-04/src/overlay-control.proto.ts":2089-2123.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantOverlayControlData1 {
    ///Proto "choice" at "proto-ui-04/src/overlay-control.proto.ts":2107-2121.
    pub choice: ::core::primitive::f64,
    ///Proto "reason" at "proto-ui-04/src/overlay-control.proto.ts":2091-2106.
    pub reason: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_1(
    left: &VerdantOverlayControlData1,
    right: &VerdantOverlayControlData1,
) -> ::core::primitive::bool {
    ((left.choice).to_bits() != (right.choice).to_bits())
        && !((left.choice).is_nan() && (right.choice).is_nan())
        || (left.reason) != (right.reason)
}
///Proto "record" at "proto-ui-04/src/overlay-control.proto.ts":2197-2233.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantOverlayControlData2 {
    ///Proto "authority" at "proto-ui-04/src/overlay-control.proto.ts":2214-2231.
    pub authority: ::std::string::String,
    ///Proto "index" at "proto-ui-04/src/overlay-control.proto.ts":2199-2213.
    pub index: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_2(
    left: &VerdantOverlayControlData2,
    right: &VerdantOverlayControlData2,
) -> ::core::primitive::bool {
    (left.authority) != (right.authority)
        || ((left.index).to_bits() != (right.index).to_bits())
            && !((left.index).is_nan() && (right.index).is_nan())
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantOverlayControlProps {
    ///Proto "label" at "proto-ui-04/src/overlay-control.proto.ts":187-225.
    pub label: ::std::string::String,
    ///Proto "open" at "proto-ui-04/src/overlay-control.proto.ts":233-273.
    pub open: ::core::primitive::bool,
    ///Proto "trapFocus" at "proto-ui-04/src/overlay-control.proto.ts":281-326.
    pub trapFocus: ::core::primitive::bool,
    ///Proto "closeOnEscape" at "proto-ui-04/src/overlay-control.proto.ts":334-383.
    pub closeOnEscape: ::core::primitive::bool,
    ///Proto "closeOnOutsidePress" at "proto-ui-04/src/overlay-control.proto.ts":391-447.
    pub closeOnOutsidePress: ::core::primitive::bool,
    ///Proto "hasDefaultChoice" at "proto-ui-04/src/overlay-control.proto.ts":455-508.
    pub hasDefaultChoice: ::core::primitive::bool,
    ///Proto "defaultChoice" at "proto-ui-04/src/overlay-control.proto.ts":516-561.
    pub defaultChoice: ::core::primitive::f64,
    ///Proto "cancelChoice" at "proto-ui-04/src/overlay-control.proto.ts":569-613.
    pub cancelChoice: ::core::primitive::f64,
    ///Proto "authority" at "proto-ui-04/src/overlay-control.proto.ts":621-663.
    pub authority: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantOverlayControlProps {
    pub fn new() -> Self {
        Self {
            label: ::std::string::String::from(""),
            open: true,
            trapFocus: true,
            closeOnEscape: true,
            closeOnOutsidePress: false,
            hasDefaultChoice: false,
            defaultChoice: ::core::primitive::f64::from_bits(0x0000000000000000_u64),
            cancelChoice: ::core::primitive::f64::from_bits(0x0000000000000000_u64),
            authority: ::std::string::String::from(""),
        }
    }
}
impl ::core::default::Default for VerdantOverlayControlProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantOverlayControlProjection {
    label: ::std::string::String,
    open: ::core::primitive::bool,
    trapFocus: ::core::primitive::bool,
    closeOnEscape: ::core::primitive::bool,
    closeOnOutsidePress: ::core::primitive::bool,
    hasDefaultChoice: ::core::primitive::bool,
    defaultChoice: ::core::primitive::f64,
    cancelChoice: ::core::primitive::f64,
    authority: ::std::string::String,
    wasOpen: ::core::primitive::bool,
    retired: ::core::primitive::bool,
    hasLastChoice: ::core::primitive::bool,
    lastChoice: ::core::primitive::f64,
    interactive: ::core::primitive::bool,
}
#[allow(non_snake_case)]
impl VerdantOverlayControlProjection {
    ///Proto "label" at "proto-ui-04/src/overlay-control.proto.ts":1164-1202.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "open" at "proto-ui-04/src/overlay-control.proto.ts":1208-1244.
    pub fn open(&self) -> ::core::primitive::bool {
        self.open
    }
    ///Proto "trapFocus" at "proto-ui-04/src/overlay-control.proto.ts":1250-1296.
    pub fn trapFocus(&self) -> ::core::primitive::bool {
        self.trapFocus
    }
    ///Proto "closeOnEscape" at "proto-ui-04/src/overlay-control.proto.ts":1302-1356.
    pub fn closeOnEscape(&self) -> ::core::primitive::bool {
        self.closeOnEscape
    }
    ///Proto "closeOnOutsidePress" at "proto-ui-04/src/overlay-control.proto.ts":1362-1428.
    pub fn closeOnOutsidePress(&self) -> ::core::primitive::bool {
        self.closeOnOutsidePress
    }
    ///Proto "hasDefaultChoice" at "proto-ui-04/src/overlay-control.proto.ts":1434-1494.
    pub fn hasDefaultChoice(&self) -> ::core::primitive::bool {
        self.hasDefaultChoice
    }
    ///Proto "defaultChoice" at "proto-ui-04/src/overlay-control.proto.ts":1500-1554.
    pub fn defaultChoice(&self) -> ::core::primitive::f64 {
        self.defaultChoice
    }
    ///Proto "cancelChoice" at "proto-ui-04/src/overlay-control.proto.ts":1560-1612.
    pub fn cancelChoice(&self) -> ::core::primitive::f64 {
        self.cancelChoice
    }
    ///Proto "authority" at "proto-ui-04/src/overlay-control.proto.ts":1618-1664.
    pub fn authority(&self) -> &::core::primitive::str {
        self.authority.as_str()
    }
    ///Proto "wasOpen" at "proto-ui-04/src/overlay-control.proto.ts":1670-1706.
    pub fn wasOpen(&self) -> ::core::primitive::bool {
        self.wasOpen
    }
    ///Proto "retired" at "proto-ui-04/src/overlay-control.proto.ts":1712-1748.
    pub fn retired(&self) -> ::core::primitive::bool {
        self.retired
    }
    ///Proto "hasLastChoice" at "proto-ui-04/src/overlay-control.proto.ts":1754-1802.
    pub fn hasLastChoice(&self) -> ::core::primitive::bool {
        self.hasLastChoice
    }
    ///Proto "lastChoice" at "proto-ui-04/src/overlay-control.proto.ts":1808-1850.
    pub fn lastChoice(&self) -> ::core::primitive::f64 {
        self.lastChoice
    }
    ///Proto "interactive" at "proto-ui-04/src/overlay-control.proto.ts":1856-1900.
    pub fn interactive(&self) -> ::core::primitive::bool {
        self.interactive
    }
}
///Proto "VerdantOverlayControl" at "proto-ui-04/src/overlay-control.proto.ts":76-4378. Authored prototype "verdant-overlay-control".
#[allow(non_camel_case_types)]
pub struct VerdantOverlayControl {
    props: VerdantOverlayControlProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantOverlayControlProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    field_0: ::core::primitive::bool,
    field_1: ::core::primitive::bool,
    field_2: ::core::primitive::bool,
    field_3: ::core::primitive::f64,
    publication: ::proto_ui_gpui_support::PublicationQueue<VerdantOverlayControlCommand>,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantOverlayControlSignal {
    ///Proto "opened" at "proto-ui-04/src/overlay-control.proto.ts":1922-1971.
    opened(VerdantOverlayControlData0),
    ///Proto "closed" at "proto-ui-04/src/overlay-control.proto.ts":1992-2041.
    closed(VerdantOverlayControlData0),
    ///Proto "dismissRequested" at "proto-ui-04/src/overlay-control.proto.ts":2072-2156.
    dismissRequested(VerdantOverlayControlData1),
    ///Proto "responded" at "proto-ui-04/src/overlay-control.proto.ts":2180-2247.
    responded(VerdantOverlayControlData2),
}
impl ::gpui::EventEmitter<VerdantOverlayControlSignal> for VerdantOverlayControl {}
impl ::gpui::EventEmitter<::proto_ui_gpui_support::SegmentFailure>
for VerdantOverlayControl {}
#[allow(non_camel_case_types)]
pub struct VerdantOverlayControlActions<'a, 'app> {
    owner: &'a mut VerdantOverlayControl,
    cx: &'a mut ::gpui::Context<'app, VerdantOverlayControl>,
}
#[allow(non_snake_case)]
impl VerdantOverlayControlActions<'_, '_> {
    ///Proto "syncOpen" at "proto-ui-04/src/overlay-control.proto.ts":2271-2764.
    pub fn syncOpen(
        &mut self,
        nextOpen: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextOpen,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantOverlayControlCommand::Action19(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "choose" at "proto-ui-04/src/overlay-control.proto.ts":2786-3055.
    pub fn choose(
        &mut self,
        index: ::core::primitive::f64,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (index, authority),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantOverlayControlCommand::Action20(argument_0, argument_1),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "cancel" at "proto-ui-04/src/overlay-control.proto.ts":3077-3460.
    pub fn cancel(
        &mut self,
        reason: ::std::string::String,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (reason, authority),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantOverlayControlCommand::Action21(argument_0, argument_1),
                        cx,
                    )
            },
            |failure, cx| cx.emit(failure),
        )
    }
    ///Proto "submit" at "proto-ui-04/src/overlay-control.proto.ts":3482-3848.
    pub fn submit(
        &mut self,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (authority,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantOverlayControlCommand::Action22(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "retire" at "proto-ui-04/src/overlay-control.proto.ts":3870-4076.
    pub fn retire(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantOverlayControlCommand::Action23(), cx)
            },
            |_, _| {},
        )
    }
}
#[allow(non_camel_case_types)]
enum VerdantOverlayControlCommand {
    Props(VerdantOverlayControlProps),
    Action19(::core::primitive::bool),
    Action20(::core::primitive::f64, ::std::string::String),
    Action21(::std::string::String, ::std::string::String),
    Action22(::std::string::String),
    Action23(),
}
#[allow(non_snake_case)]
impl VerdantOverlayControl {
    ///Proto "interactive" at "proto-ui-04/src/overlay-control.proto.ts":1060-1157.
    #[allow(unused_variables)]
    fn __pui_f18_b0(
        input_p1: &::core::primitive::bool,
        input_f1: &::core::primitive::bool,
    ) -> ::core::primitive::bool {
        let local_0: ::core::primitive::bool;
        if *input_p1 {
            local_0 = !(*input_f1);
        } else {
            local_0 = false;
        }
        local_0
    }
    ///Proto "cancel" at "proto-ui-04/src/overlay-control.proto.ts":3077-3460.
    #[allow(unused_variables)]
    fn __pui_f21_b0(
        argument_0: &::core::primitive::str,
        argument_1: &::core::primitive::str,
        input_p8: &::std::string::String,
        input_p7: &::core::primitive::f64,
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
            ::core::primitive::f64,
        >,
        signals: &mut ::std::vec::Vec<VerdantOverlayControlSignal>,
    ) -> ::core::result::Result<(), ::proto_ui_gpui_support::SegmentFailure> {
        let local_2: ::core::primitive::bool;
        if *pending_1.read() {
            local_2 = true;
        } else {
            local_2 = !(((input_p8).as_str()) == (argument_1));
        }
        if local_2 {
            return ::core::result::Result::Ok(());
        }
        let local_3: ::core::primitive::f64 = *input_p7;
        {
            let next = true;
            pending_2.write(next);
        }
        {
            let next = local_3;
            pending_3.write(next);
        }
        signals
            .push(
                VerdantOverlayControlSignal::dismissRequested(VerdantOverlayControlData1 {
                    reason: ::std::string::String::from(argument_0),
                    choice: local_3,
                }),
            );
        signals
            .push(
                VerdantOverlayControlSignal::responded(VerdantOverlayControlData2 {
                    index: local_3,
                    authority: ::std::string::String::from(argument_1),
                }),
            );
        ::core::result::Result::Ok(())
    }
    pub fn new(props: VerdantOverlayControlProps) -> Self {
        let field_0 = false;
        let field_1 = false;
        let field_2 = false;
        let field_3 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        Self {
            props,
            appearance: ::core::option::Option::None,
            field_0,
            field_1,
            field_2,
            field_3,
            publication: ::core::default::Default::default(),
        }
    }
    pub fn with_appearance(
        mut self,
        style: impl ::core::ops::Fn(
            &VerdantOverlayControlProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantOverlayControlProjection {
        VerdantOverlayControlProjection {
            label: ::std::string::String::from((&self.props.label).as_str()),
            open: *&self.props.open,
            trapFocus: *&self.props.trapFocus,
            closeOnEscape: *&self.props.closeOnEscape,
            closeOnOutsidePress: *&self.props.closeOnOutsidePress,
            hasDefaultChoice: *&self.props.hasDefaultChoice,
            defaultChoice: *&self.props.defaultChoice,
            cancelChoice: *&self.props.cancelChoice,
            authority: ::std::string::String::from((&self.props.authority).as_str()),
            wasOpen: *&self.field_0,
            retired: *&self.field_1,
            hasLastChoice: *&self.field_2,
            lastChoice: *&self.field_3,
            interactive: Self::__pui_f18_b0(&self.props.open, &self.field_1),
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantOverlayControlProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantOverlayControlCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantOverlayControlProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.label) != (props.label)
            || (self.props.open) != (props.open)
            || (self.props.trapFocus) != (props.trapFocus)
            || (self.props.closeOnEscape) != (props.closeOnEscape)
            || (self.props.closeOnOutsidePress) != (props.closeOnOutsidePress)
            || (self.props.hasDefaultChoice) != (props.hasDefaultChoice)
            || ((self.props.defaultChoice).to_bits() != (props.defaultChoice).to_bits())
                && !((self.props.defaultChoice).is_nan()
                    && (props.defaultChoice).is_nan())
            || ((self.props.cancelChoice).to_bits() != (props.cancelChoice).to_bits())
                && !((self.props.cancelChoice).is_nan() && (props.cancelChoice).is_nan())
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
    ) -> VerdantOverlayControlActions<'a, 'app> {
        VerdantOverlayControlActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantOverlayControlCommand,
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
        command: VerdantOverlayControlCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantOverlayControlCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantOverlayControlCommand::Action19(argument_0) => {
                let mut changed = false;
                let previous_0 = self.field_0.clone();
                let previous_1 = self.field_1.clone();
                let local_1: ::core::primitive::bool;
                let local_2: ::core::primitive::bool;
                let local_3: ::core::primitive::bool = *&self.field_0;
                let local_4: ::std::string::String = ::std::string::String::from(
                    (&self.props.authority).as_str(),
                );
                if argument_0 {
                    local_1 = !(local_3);
                } else {
                    local_1 = false;
                }
                if local_1 {
                    self.field_0 = true;
                    self.field_1 = false;
                    {
                        let next = false;
                        changed |= (self.field_2) != (next);
                        self.field_2 = next;
                    }
                    {
                        let signal = VerdantOverlayControlSignal::opened(VerdantOverlayControlData0 {
                            authority: ::std::string::String::from((local_4).as_str()),
                        });
                        ::proto_ui_gpui_support::publish_action(
                            cx,
                            |cx| {
                                if changed || (previous_0) != (self.field_0)
                                    || (previous_1) != (self.field_1)
                                {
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
                    if !(argument_0) {
                        local_2 = local_3;
                    } else {
                        local_2 = false;
                    }
                    if local_2 {
                        self.field_0 = false;
                        self.field_1 = true;
                        {
                            let signal = VerdantOverlayControlSignal::closed(VerdantOverlayControlData0 {
                                authority: ::std::string::String::from((local_4).as_str()),
                            });
                            ::proto_ui_gpui_support::publish_action(
                                cx,
                                |cx| {
                                    if changed || (previous_0) != (self.field_0)
                                        || (previous_1) != (self.field_1)
                                    {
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
                            if changed || (previous_0) != (self.field_0)
                                || (previous_1) != (self.field_1)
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
                }
            }
            VerdantOverlayControlCommand::Action20(argument_0, argument_1) => {
                let mut changed = false;
                let local_2: ::core::primitive::bool;
                if *&self.field_1 {
                    local_2 = true;
                } else {
                    local_2 = !(((&self.props.authority).as_str())
                        == ((argument_1).as_str()));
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
                    let next = true;
                    changed |= (self.field_2) != (next);
                    self.field_2 = next;
                }
                {
                    let next = argument_0;
                    changed
                        |= ((self.field_3).to_bits() != (next).to_bits())
                            && !((self.field_3).is_nan() && (next).is_nan());
                    self.field_3 = next;
                }
                {
                    let signal = VerdantOverlayControlSignal::responded(VerdantOverlayControlData2 {
                        index: argument_0,
                        authority: ::std::string::String::from((argument_1).as_str()),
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
            VerdantOverlayControlCommand::Action21(argument_0, argument_1) => {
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
                let mut signals = ::std::vec::Vec::new();
                if let ::core::result::Result::Err(failure) = Self::__pui_f21_b0(
                    (argument_0).as_str(),
                    (argument_1).as_str(),
                    &self.props.authority,
                    &self.props.cancelChoice,
                    &mut pending_0,
                    &mut pending_1,
                    &mut pending_2,
                    &mut pending_3,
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
                    changed
                        |= ((self.field_3).to_bits() != (next).to_bits())
                            && !((self.field_3).is_nan() && (next).is_nan());
                    self.field_3 = next;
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
            VerdantOverlayControlCommand::Action22(argument_0) => {
                let mut changed = false;
                let local_1: ::core::primitive::bool;
                if *&self.field_1 {
                    local_1 = true;
                } else {
                    local_1 = !(((&self.props.authority).as_str())
                        == ((argument_0).as_str()));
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
                if !(*&self.props.hasDefaultChoice) {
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
                let local_2: ::core::primitive::f64 = *&self.props.defaultChoice;
                {
                    let next = true;
                    changed |= (self.field_2) != (next);
                    self.field_2 = next;
                }
                {
                    let next = local_2;
                    changed
                        |= ((self.field_3).to_bits() != (next).to_bits())
                            && !((self.field_3).is_nan() && (next).is_nan());
                    self.field_3 = next;
                }
                {
                    let signal = VerdantOverlayControlSignal::responded(VerdantOverlayControlData2 {
                        index: local_2,
                        authority: ::std::string::String::from((argument_0).as_str()),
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
            VerdantOverlayControlCommand::Action23() => {
                let mut changed = false;
                {
                    let next = true;
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                if *&self.field_0 {
                    {
                        let next = false;
                        changed |= (self.field_0) != (next);
                        self.field_0 = next;
                    }
                    {
                        let signal = VerdantOverlayControlSignal::closed(VerdantOverlayControlData0 {
                            authority: ::std::string::String::from(
                                (&self.props.authority).as_str(),
                            ),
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
impl ::gpui::Render for VerdantOverlayControl {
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
        //Proto "text region" at "proto-ui-04/src/overlay-control.proto.ts":4342-4367.
        let text_1 = ::gpui::SharedString::from(
            ::std::string::String::from((&self.props.label).as_str()),
        );
        {
            //Proto "section" at "proto-ui-04/src/overlay-control.proto.ts":4314-4369.
            let mut node = ::gpui::div()
                .id(("VerdantOverlayControl", cx.entity_id()))
                .role(::gpui::Role::Section);
            if let ::core::option::Option::Some(appearance) = &self.appearance {
                appearance(&self.projection(), node.style());
            }
            node = node
                .child(
                    ::gpui::Text::new(
                        ("VerdantOverlayControl/1", cx.entity_id()).into(),
                        text_1,
                    ),
                );
            node
        }
    }
}
