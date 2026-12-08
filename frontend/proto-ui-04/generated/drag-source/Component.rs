///Proto "record" at "proto-ui-04/src/drag-source.proto.ts":1577-1614.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantDragSourceData0 {
    ///Proto "generation" at "proto-ui-04/src/drag-source.proto.ts":1594-1612.
    pub generation: ::core::primitive::f64,
    ///Proto "token" at "proto-ui-04/src/drag-source.proto.ts":1579-1593.
    pub token: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantDragSourceData0,
    right: &VerdantDragSourceData0,
) -> ::core::primitive::bool {
    ((left.generation).to_bits() != (right.generation).to_bits())
        && !((left.generation).is_nan() && (right.generation).is_nan())
        || ((left.token).to_bits() != (right.token).to_bits())
            && !((left.token).is_nan() && (right.token).is_nan())
}
///Proto "record" at "proto-ui-04/src/drag-source.proto.ts":1674-1691.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantDragSourceData1 {
    ///Proto "token" at "proto-ui-04/src/drag-source.proto.ts":1676-1689.
    pub token: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_1(
    left: &VerdantDragSourceData1,
    right: &VerdantDragSourceData1,
) -> ::core::primitive::bool {
    ((left.token).to_bits() != (right.token).to_bits())
        && !((left.token).is_nan() && (right.token).is_nan())
}
///Proto "record" at "proto-ui-04/src/drag-source.proto.ts":1749-1782.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantDragSourceData2 {
    ///Proto "reason" at "proto-ui-04/src/drag-source.proto.ts":1766-1780.
    pub reason: ::std::string::String,
    ///Proto "token" at "proto-ui-04/src/drag-source.proto.ts":1751-1765.
    pub token: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_2(
    left: &VerdantDragSourceData2,
    right: &VerdantDragSourceData2,
) -> ::core::primitive::bool {
    (left.reason) != (right.reason)
        || ((left.token).to_bits() != (right.token).to_bits())
            && !((left.token).is_nan() && (right.token).is_nan())
}
///Proto "record" at "proto-ui-04/src/drag-source.proto.ts":1844-1861.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantDragSourceData3 {
    ///Proto "label" at "proto-ui-04/src/drag-source.proto.ts":1846-1859.
    pub label: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_3(
    left: &VerdantDragSourceData3,
    right: &VerdantDragSourceData3,
) -> ::core::primitive::bool {
    (left.label) != (right.label)
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantDragSourceProps {
    ///Proto "label" at "proto-ui-04/src/drag-source.proto.ts":183-221.
    pub label: ::std::string::String,
    ///Proto "disabled" at "proto-ui-04/src/drag-source.proto.ts":229-274.
    pub disabled: ::core::primitive::bool,
    ///Proto "authority" at "proto-ui-04/src/drag-source.proto.ts":282-324.
    pub authority: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantDragSourceProps {
    pub fn new() -> Self {
        Self {
            label: ::std::string::String::from(""),
            disabled: false,
            authority: ::std::string::String::from(""),
        }
    }
}
impl ::core::default::Default for VerdantDragSourceProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantDragSourceProjection {
    label: ::std::string::String,
    disabled: ::core::primitive::bool,
    authority: ::std::string::String,
    live: ::core::primitive::bool,
    activeToken: ::core::primitive::f64,
    leaseAuthority: ::std::string::String,
    leaseGeneration: ::core::primitive::f64,
    dragging: ::core::primitive::bool,
    canBegin: ::core::primitive::bool,
    canChoose: ::core::primitive::bool,
}
#[allow(non_snake_case)]
impl VerdantDragSourceProjection {
    ///Proto "label" at "proto-ui-04/src/drag-source.proto.ts":1059-1097.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "disabled" at "proto-ui-04/src/drag-source.proto.ts":1103-1147.
    pub fn disabled(&self) -> ::core::primitive::bool {
        self.disabled
    }
    ///Proto "authority" at "proto-ui-04/src/drag-source.proto.ts":1153-1199.
    pub fn authority(&self) -> &::core::primitive::str {
        self.authority.as_str()
    }
    ///Proto "live" at "proto-ui-04/src/drag-source.proto.ts":1205-1235.
    pub fn live(&self) -> ::core::primitive::bool {
        self.live
    }
    ///Proto "activeToken" at "proto-ui-04/src/drag-source.proto.ts":1241-1285.
    pub fn activeToken(&self) -> ::core::primitive::f64 {
        self.activeToken
    }
    ///Proto "leaseAuthority" at "proto-ui-04/src/drag-source.proto.ts":1291-1341.
    pub fn leaseAuthority(&self) -> &::core::primitive::str {
        self.leaseAuthority.as_str()
    }
    ///Proto "leaseGeneration" at "proto-ui-04/src/drag-source.proto.ts":1347-1399.
    pub fn leaseGeneration(&self) -> ::core::primitive::f64 {
        self.leaseGeneration
    }
    ///Proto "dragging" at "proto-ui-04/src/drag-source.proto.ts":1405-1443.
    pub fn dragging(&self) -> ::core::primitive::bool {
        self.dragging
    }
    ///Proto "canBegin" at "proto-ui-04/src/drag-source.proto.ts":1449-1487.
    pub fn canBegin(&self) -> ::core::primitive::bool {
        self.canBegin
    }
    ///Proto "canChoose" at "proto-ui-04/src/drag-source.proto.ts":1493-1533.
    pub fn canChoose(&self) -> ::core::primitive::bool {
        self.canChoose
    }
}
///Proto "VerdantDragSource" at "proto-ui-04/src/drag-source.proto.ts":76-4380. Authored prototype "verdant-drag-source".
#[allow(non_camel_case_types)]
pub struct VerdantDragSource {
    props: VerdantDragSourceProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantDragSourceProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    field_0: ::core::primitive::bool,
    field_1: ::core::primitive::f64,
    field_2: ::std::string::String,
    field_3: ::core::primitive::f64,
    publication: ::proto_ui_gpui_support::PublicationQueue<VerdantDragSourceCommand>,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantDragSourceSignal {
    ///Proto "dragStarted" at "proto-ui-04/src/drag-source.proto.ts":1560-1630.
    dragStarted(VerdantDragSourceData0),
    ///Proto "dragAccepted" at "proto-ui-04/src/drag-source.proto.ts":1657-1708.
    dragAccepted(VerdantDragSourceData1),
    ///Proto "dragEnded" at "proto-ui-04/src/drag-source.proto.ts":1732-1796.
    dragEnded(VerdantDragSourceData2),
    ///Proto "chooserRequested" at "proto-ui-04/src/drag-source.proto.ts":1827-1882.
    chooserRequested(VerdantDragSourceData3),
}
impl ::gpui::EventEmitter<VerdantDragSourceSignal> for VerdantDragSource {}
#[allow(non_camel_case_types)]
pub struct VerdantDragSourceActions<'a, 'app> {
    owner: &'a mut VerdantDragSource,
    cx: &'a mut ::gpui::Context<'app, VerdantDragSource>,
}
#[allow(non_snake_case)]
impl VerdantDragSourceActions<'_, '_> {
    ///Proto "begin" at "proto-ui-04/src/drag-source.proto.ts":1903-2289.
    pub fn begin(
        &mut self,
        token: ::core::primitive::f64,
        generation: ::core::primitive::f64,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (token, generation, authority),
            |view, cx, (argument_0, argument_1, argument_2)| {
                view
                    .__pui_submit(
                        VerdantDragSourceCommand::Action16(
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
    ///Proto "accept" at "proto-ui-04/src/drag-source.proto.ts":2311-2707.
    pub fn accept(
        &mut self,
        token: ::core::primitive::f64,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (token, authority),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantDragSourceCommand::Action17(argument_0, argument_1),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "end" at "proto-ui-04/src/drag-source.proto.ts":2726-3004.
    pub fn end(
        &mut self,
        token: ::core::primitive::f64,
        reason: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (token, reason),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantDragSourceCommand::Action18(argument_0, argument_1),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "invalidateAuthority" at "proto-ui-04/src/drag-source.proto.ts":3039-3412.
    pub fn invalidateAuthority(
        &mut self,
        nextAuthority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextAuthority,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantDragSourceCommand::Action19(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "triggerChooser" at "proto-ui-04/src/drag-source.proto.ts":3442-3616.
    pub fn triggerChooser(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| view.__pui_submit(VerdantDragSourceCommand::Action20(), cx),
            |_, _| {},
        )
    }
    ///Proto "retire" at "proto-ui-04/src/drag-source.proto.ts":3638-3958.
    pub fn retire(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| view.__pui_submit(VerdantDragSourceCommand::Action21(), cx),
            |_, _| {},
        )
    }
}
#[allow(non_camel_case_types)]
enum VerdantDragSourceCommand {
    Props(VerdantDragSourceProps),
    Action16(::core::primitive::f64, ::core::primitive::f64, ::std::string::String),
    Action17(::core::primitive::f64, ::std::string::String),
    Action18(::core::primitive::f64, ::std::string::String),
    Action19(::std::string::String),
    Action20(),
    Action21(),
}
#[allow(non_snake_case)]
impl VerdantDragSource {
    ///Proto "canBegin" at "proto-ui-04/src/drag-source.proto.ts":806-932.
    #[allow(unused_variables)]
    fn __pui_f14_b0(
        input_f0: &::core::primitive::bool,
        input_p1: &::core::primitive::bool,
        input_f1: &::core::primitive::f64,
    ) -> ::core::primitive::bool {
        let local_0: ::core::primitive::bool;
        let local_1: ::core::primitive::bool;
        if *input_f0 {
            local_0 = !(*input_p1);
        } else {
            local_0 = false;
        }
        if local_0 {
            local_1 = (*input_f1)
                == (::core::primitive::f64::from_bits(0x0000000000000000_u64));
        } else {
            local_1 = false;
        }
        local_1
    }
    ///Proto "canChoose" at "proto-ui-04/src/drag-source.proto.ts":956-1052.
    #[allow(unused_variables)]
    fn __pui_f15_b0(
        input_f0: &::core::primitive::bool,
        input_p1: &::core::primitive::bool,
    ) -> ::core::primitive::bool {
        let local_0: ::core::primitive::bool;
        if *input_f0 {
            local_0 = !(*input_p1);
        } else {
            local_0 = false;
        }
        local_0
    }
    pub fn new(props: VerdantDragSourceProps) -> Self {
        let field_0 = true;
        let field_1 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        let field_2 = ::std::string::String::from("");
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
            &VerdantDragSourceProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantDragSourceProjection {
        VerdantDragSourceProjection {
            label: ::std::string::String::from((&self.props.label).as_str()),
            disabled: *&self.props.disabled,
            authority: ::std::string::String::from((&self.props.authority).as_str()),
            live: *&self.field_0,
            activeToken: *&self.field_1,
            leaseAuthority: ::std::string::String::from((&self.field_2).as_str()),
            leaseGeneration: *&self.field_3,
            dragging: !((*&self.field_1)
                == (::core::primitive::f64::from_bits(0x0000000000000000_u64))),
            canBegin: Self::__pui_f14_b0(
                &self.field_0,
                &self.props.disabled,
                &self.field_1,
            ),
            canChoose: Self::__pui_f15_b0(&self.field_0, &self.props.disabled),
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantDragSourceProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantDragSourceCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantDragSourceProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.label) != (props.label)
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
    ) -> VerdantDragSourceActions<'a, 'app> {
        VerdantDragSourceActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantDragSourceCommand,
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
        command: VerdantDragSourceCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantDragSourceCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantDragSourceCommand::Action16(argument_0, argument_1, argument_2) => {
                let mut changed = false;
                let local_3: ::core::primitive::bool;
                let local_4: ::core::primitive::bool;
                if !(*&self.field_0) {
                    local_3 = true;
                } else {
                    local_3 = *&self.props.disabled;
                }
                if local_3 {
                    local_4 = true;
                } else {
                    local_4 = !((*&self.field_1)
                        == (::core::primitive::f64::from_bits(0x0000000000000000_u64)));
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
                if (argument_0)
                    == (::core::primitive::f64::from_bits(0x0000000000000000_u64))
                {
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
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                {
                    let next = ::std::string::String::from((argument_2).as_str());
                    changed |= (self.field_2) != (next);
                    self.field_2 = next;
                }
                {
                    let next = argument_1;
                    changed
                        |= ((self.field_3).to_bits() != (next).to_bits())
                            && !((self.field_3).is_nan() && (next).is_nan());
                    self.field_3 = next;
                }
                {
                    let signal = VerdantDragSourceSignal::dragStarted(VerdantDragSourceData0 {
                        token: argument_0,
                        generation: argument_1,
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
            VerdantDragSourceCommand::Action17(argument_0, argument_1) => {
                let mut changed = false;
                let local_2: ::core::primitive::bool;
                let local_3: ::core::primitive::bool;
                let local_4: ::core::primitive::bool;
                if !(*&self.field_0) {
                    local_2 = true;
                } else {
                    local_2 = !((*&self.field_1) == (argument_0));
                }
                if local_2 {
                    local_3 = true;
                } else {
                    local_3 = (argument_0)
                        == (::core::primitive::f64::from_bits(0x0000000000000000_u64));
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
                if !(((&self.field_2).as_str()) == ((argument_1).as_str())) {
                    local_4 = true;
                } else {
                    local_4 = !(((&self.props.authority).as_str())
                        == ((argument_1).as_str()));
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
                {
                    let next = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_2) != (next);
                    self.field_2 = next;
                }
                {
                    let next = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
                    changed
                        |= ((self.field_3).to_bits() != (next).to_bits())
                            && !((self.field_3).is_nan() && (next).is_nan());
                    self.field_3 = next;
                }
                {
                    let signal = VerdantDragSourceSignal::dragAccepted(VerdantDragSourceData1 {
                        token: argument_0,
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
            VerdantDragSourceCommand::Action18(argument_0, argument_1) => {
                let mut changed = false;
                let local_2: ::core::primitive::bool;
                if !((*&self.field_1) == (argument_0)) {
                    local_2 = true;
                } else {
                    local_2 = (argument_0)
                        == (::core::primitive::f64::from_bits(0x0000000000000000_u64));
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
                    let next = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_2) != (next);
                    self.field_2 = next;
                }
                {
                    let next = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
                    changed
                        |= ((self.field_3).to_bits() != (next).to_bits())
                            && !((self.field_3).is_nan() && (next).is_nan());
                    self.field_3 = next;
                }
                {
                    let signal = VerdantDragSourceSignal::dragEnded(VerdantDragSourceData2 {
                        token: argument_0,
                        reason: ::std::string::String::from((argument_1).as_str()),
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
            VerdantDragSourceCommand::Action19(argument_0) => {
                let mut changed = false;
                let local_1: ::core::primitive::bool;
                let local_2: ::core::primitive::f64 = *&self.field_1;
                if (local_2)
                    == (::core::primitive::f64::from_bits(0x0000000000000000_u64))
                {
                    local_1 = true;
                } else {
                    local_1 = ((&self.field_2).as_str()) == ((argument_0).as_str());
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
                    let next = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                {
                    let next = ::std::string::String::from("");
                    changed |= (self.field_2) != (next);
                    self.field_2 = next;
                }
                {
                    let next = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
                    changed
                        |= ((self.field_3).to_bits() != (next).to_bits())
                            && !((self.field_3).is_nan() && (next).is_nan());
                    self.field_3 = next;
                }
                {
                    let signal = VerdantDragSourceSignal::dragEnded(VerdantDragSourceData2 {
                        token: local_2,
                        reason: ::std::string::String::from("authority-changed"),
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
            VerdantDragSourceCommand::Action20() => {
                let local_0: ::core::primitive::bool;
                if !(*&self.field_0) {
                    local_0 = true;
                } else {
                    local_0 = *&self.props.disabled;
                }
                if local_0 {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantDragSourceSignal::chooserRequested(VerdantDragSourceData3 {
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
            VerdantDragSourceCommand::Action21() => {
                let mut changed = false;
                {
                    let next = false;
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                let local_0: ::core::primitive::f64 = *&self.field_1;
                if !((local_0)
                    == (::core::primitive::f64::from_bits(0x0000000000000000_u64)))
                {
                    {
                        let next = ::core::primitive::f64::from_bits(
                            0x0000000000000000_u64,
                        );
                        changed
                            |= ((self.field_1).to_bits() != (next).to_bits())
                                && !((self.field_1).is_nan() && (next).is_nan());
                        self.field_1 = next;
                    }
                    {
                        let next = ::std::string::String::from("");
                        changed |= (self.field_2) != (next);
                        self.field_2 = next;
                    }
                    {
                        let next = ::core::primitive::f64::from_bits(
                            0x0000000000000000_u64,
                        );
                        changed
                            |= ((self.field_3).to_bits() != (next).to_bits())
                                && !((self.field_3).is_nan() && (next).is_nan());
                        self.field_3 = next;
                    }
                    {
                        let signal = VerdantDragSourceSignal::dragEnded(VerdantDragSourceData2 {
                            token: local_0,
                            reason: ::std::string::String::from("retired"),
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
impl ::gpui::Render for VerdantDragSource {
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
        //Proto "text region" at "proto-ui-04/src/drag-source.proto.ts":4344-4369.
        let text_1 = ::gpui::SharedString::from(
            ::std::string::String::from((&self.props.label).as_str()),
        );
        {
            //Proto "button" at "proto-ui-04/src/drag-source.proto.ts":4317-4371.
            let mut node = ::gpui::div()
                .id(("VerdantDragSource", cx.entity_id()))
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
                                    view.__pui_submit(VerdantDragSourceCommand::Action20(), cx)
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
