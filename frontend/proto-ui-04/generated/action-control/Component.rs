///Proto "record" at "proto-ui-04/src/action-control.proto.ts":1882-1919.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantActionControlData0 {
    ///Proto "origin" at "proto-ui-04/src/action-control.proto.ts":1884-1899.
    pub origin: ::std::string::String,
    ///Proto "selected" at "proto-ui-04/src/action-control.proto.ts":1900-1917.
    pub selected: ::core::primitive::bool,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantActionControlData0,
    right: &VerdantActionControlData0,
) -> ::core::primitive::bool {
    (left.origin) != (right.origin) || (left.selected) != (right.selected)
}
///Proto "record" at "proto-ui-04/src/action-control.proto.ts":2070-2087.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantActionControlData1 {
    ///Proto "label" at "proto-ui-04/src/action-control.proto.ts":2072-2085.
    pub label: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_1(
    left: &VerdantActionControlData1,
    right: &VerdantActionControlData1,
) -> ::core::primitive::bool {
    (left.label) != (right.label)
}
///Proto "record" at "proto-ui-04/src/action-control.proto.ts":2142-2159.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantActionControlData2 {
    ///Proto "index" at "proto-ui-04/src/action-control.proto.ts":2144-2157.
    pub index: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_2(
    left: &VerdantActionControlData2,
    right: &VerdantActionControlData2,
) -> ::core::primitive::bool {
    ((left.index).to_bits() != (right.index).to_bits())
        && !((left.index).is_nan() && (right.index).is_nan())
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantActionControlProps {
    ///Proto "label" at "proto-ui-04/src/action-control.proto.ts":186-224.
    pub label: ::std::string::String,
    ///Proto "selected" at "proto-ui-04/src/action-control.proto.ts":232-277.
    pub selected: ::core::primitive::bool,
    ///Proto "selectable" at "proto-ui-04/src/action-control.proto.ts":285-332.
    pub selectable: ::core::primitive::bool,
    ///Proto "disabled" at "proto-ui-04/src/action-control.proto.ts":340-385.
    pub disabled: ::core::primitive::bool,
    ///Proto "popupOpen" at "proto-ui-04/src/action-control.proto.ts":393-439.
    pub popupOpen: ::core::primitive::bool,
    ///Proto "tabStop" at "proto-ui-04/src/action-control.proto.ts":447-490.
    pub tabStop: ::core::primitive::bool,
    ///Proto "authority" at "proto-ui-04/src/action-control.proto.ts":498-540.
    pub authority: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantActionControlProps {
    pub fn new() -> Self {
        Self {
            label: ::std::string::String::from(""),
            selected: false,
            selectable: false,
            disabled: false,
            popupOpen: false,
            tabStop: true,
            authority: ::std::string::String::from(""),
        }
    }
}
impl ::core::default::Default for VerdantActionControlProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantActionControlProjection {
    label: ::std::string::String,
    selected: ::core::primitive::bool,
    selectable: ::core::primitive::bool,
    disabled: ::core::primitive::bool,
    pressed: ::core::primitive::bool,
    focused: ::core::primitive::bool,
    visualPressed: ::core::primitive::bool,
    proposedSelected: ::core::primitive::bool,
    effectiveTabStop: ::core::primitive::bool,
    activationCount: ::core::primitive::f64,
    authority: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantActionControlProjection {
    ///Proto "label" at "proto-ui-04/src/action-control.proto.ts":1280-1318.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "selected" at "proto-ui-04/src/action-control.proto.ts":1324-1368.
    pub fn selected(&self) -> ::core::primitive::bool {
        self.selected
    }
    ///Proto "selectable" at "proto-ui-04/src/action-control.proto.ts":1374-1422.
    pub fn selectable(&self) -> ::core::primitive::bool {
        self.selectable
    }
    ///Proto "disabled" at "proto-ui-04/src/action-control.proto.ts":1428-1472.
    pub fn disabled(&self) -> ::core::primitive::bool {
        self.disabled
    }
    ///Proto "pressed" at "proto-ui-04/src/action-control.proto.ts":1478-1514.
    pub fn pressed(&self) -> ::core::primitive::bool {
        self.pressed
    }
    ///Proto "focused" at "proto-ui-04/src/action-control.proto.ts":1520-1556.
    pub fn focused(&self) -> ::core::primitive::bool {
        self.focused
    }
    ///Proto "visualPressed" at "proto-ui-04/src/action-control.proto.ts":1562-1610.
    pub fn visualPressed(&self) -> ::core::primitive::bool {
        self.visualPressed
    }
    ///Proto "proposedSelected" at "proto-ui-04/src/action-control.proto.ts":1616-1670.
    pub fn proposedSelected(&self) -> ::core::primitive::bool {
        self.proposedSelected
    }
    ///Proto "effectiveTabStop" at "proto-ui-04/src/action-control.proto.ts":1676-1730.
    pub fn effectiveTabStop(&self) -> ::core::primitive::bool {
        self.effectiveTabStop
    }
    ///Proto "activationCount" at "proto-ui-04/src/action-control.proto.ts":1736-1788.
    pub fn activationCount(&self) -> ::core::primitive::f64 {
        self.activationCount
    }
    ///Proto "authority" at "proto-ui-04/src/action-control.proto.ts":1794-1840.
    pub fn authority(&self) -> &::core::primitive::str {
        self.authority.as_str()
    }
}
///Proto "VerdantActionControl" at "proto-ui-04/src/action-control.proto.ts":76-4604. Authored prototype "verdant-action-control".
#[allow(non_camel_case_types)]
pub struct VerdantActionControl {
    props: VerdantActionControlProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantActionControlProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    field_0: ::core::primitive::bool,
    field_1: ::core::primitive::bool,
    field_2: ::core::primitive::f64,
    publication: ::proto_ui_gpui_support::PublicationQueue<VerdantActionControlCommand>,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantActionControlSignal {
    ///Proto "activated" at "proto-ui-04/src/action-control.proto.ts":1865-1933.
    activated(VerdantActionControlData0),
    ///Proto "contextMenu" at "proto-ui-04/src/action-control.proto.ts":1959-2029.
    contextMenu(VerdantActionControlData0),
    ///Proto "submitted" at "proto-ui-04/src/action-control.proto.ts":2053-2101.
    submitted(VerdantActionControlData1),
    ///Proto "navigated" at "proto-ui-04/src/action-control.proto.ts":2125-2173.
    navigated(VerdantActionControlData2),
}
impl ::gpui::EventEmitter<VerdantActionControlSignal> for VerdantActionControl {}
#[allow(non_camel_case_types)]
pub struct VerdantActionControlActions<'a, 'app> {
    owner: &'a mut VerdantActionControl,
    cx: &'a mut ::gpui::Context<'app, VerdantActionControl>,
}
#[allow(non_snake_case)]
impl VerdantActionControlActions<'_, '_> {
    ///Proto "pointerDown" at "proto-ui-04/src/action-control.proto.ts":2200-2316.
    pub fn pointerDown(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantActionControlCommand::Action17(), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "pointerUp" at "proto-ui-04/src/action-control.proto.ts":2341-2450.
    pub fn pointerUp(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantActionControlCommand::Action18(), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "setFocused" at "proto-ui-04/src/action-control.proto.ts":2476-2664.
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
                view.__pui_submit(VerdantActionControlCommand::Action19(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "activate" at "proto-ui-04/src/action-control.proto.ts":2688-3025.
    pub fn activate(
        &mut self,
        origin: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (origin,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantActionControlCommand::Action20(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "contextActivate" at "proto-ui-04/src/action-control.proto.ts":3056-3309.
    pub fn contextActivate(
        &mut self,
        origin: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (origin,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantActionControlCommand::Action21(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "submit" at "proto-ui-04/src/action-control.proto.ts":3331-3472.
    pub fn submit(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantActionControlCommand::Action22(), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "navigate" at "proto-ui-04/src/action-control.proto.ts":3496-3632.
    pub fn navigate(
        &mut self,
        index: ::core::primitive::f64,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (index,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantActionControlCommand::Action23(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "reset" at "proto-ui-04/src/action-control.proto.ts":3653-3721.
    pub fn reset(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantActionControlCommand::Action24(), cx)
            },
            |_, _| {},
        )
    }
}
#[allow(non_camel_case_types)]
enum VerdantActionControlCommand {
    Props(VerdantActionControlProps),
    Action17(),
    Action18(),
    Action19(::core::primitive::bool),
    Action20(::std::string::String),
    Action21(::std::string::String),
    Action22(),
    Action23(::core::primitive::f64),
    Action24(),
    Action25(),
}
#[allow(non_snake_case)]
impl VerdantActionControl {
    ///Proto "visualPressed" at "proto-ui-04/src/action-control.proto.ts":850-984.
    #[allow(unused_variables)]
    fn __pui_f14_b0(
        input_p3: &::core::primitive::bool,
        input_f0: &::core::primitive::bool,
        input_p4: &::core::primitive::bool,
    ) -> ::core::primitive::bool {
        let local_0: ::core::primitive::bool;
        let local_1: ::core::primitive::bool;
        if !(*input_p3) {
            if *input_f0 {
                local_0 = true;
            } else {
                local_0 = *input_p4;
            }
            local_1 = local_0;
        } else {
            local_1 = false;
        }
        local_1
    }
    ///Proto "proposedSelected" at "proto-ui-04/src/action-control.proto.ts":1015-1130.
    #[allow(unused_variables)]
    fn __pui_f15_b0(
        input_p2: &::core::primitive::bool,
        input_p1: &::core::primitive::bool,
    ) -> ::core::primitive::bool {
        let local_0: ::core::primitive::bool;
        if *input_p2 {
            local_0 = !(*input_p1);
        } else {
            local_0 = false;
        }
        local_0
    }
    ///Proto "effectiveTabStop" at "proto-ui-04/src/action-control.proto.ts":1161-1273.
    #[allow(unused_variables)]
    fn __pui_f16_b0(
        input_p5: &::core::primitive::bool,
        input_p3: &::core::primitive::bool,
    ) -> ::core::primitive::bool {
        let local_0: ::core::primitive::bool;
        if *input_p5 {
            local_0 = !(*input_p3);
        } else {
            local_0 = false;
        }
        local_0
    }
    pub fn new(props: VerdantActionControlProps) -> Self {
        let field_0 = false;
        let field_1 = false;
        let field_2 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        Self {
            props,
            appearance: ::core::option::Option::None,
            field_0,
            field_1,
            field_2,
            publication: ::core::default::Default::default(),
        }
    }
    pub fn with_appearance(
        mut self,
        style: impl ::core::ops::Fn(
            &VerdantActionControlProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantActionControlProjection {
        VerdantActionControlProjection {
            label: ::std::string::String::from((&self.props.label).as_str()),
            selected: *&self.props.selected,
            selectable: *&self.props.selectable,
            disabled: *&self.props.disabled,
            pressed: *&self.field_0,
            focused: *&self.field_1,
            visualPressed: Self::__pui_f14_b0(
                &self.props.disabled,
                &self.field_0,
                &self.props.popupOpen,
            ),
            proposedSelected: Self::__pui_f15_b0(
                &self.props.selectable,
                &self.props.selected,
            ),
            effectiveTabStop: Self::__pui_f16_b0(
                &self.props.tabStop,
                &self.props.disabled,
            ),
            activationCount: *&self.field_2,
            authority: ::std::string::String::from((&self.props.authority).as_str()),
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantActionControlProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantActionControlCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantActionControlProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.label) != (props.label)
            || (self.props.selected) != (props.selected)
            || (self.props.selectable) != (props.selectable)
            || (self.props.disabled) != (props.disabled)
            || (self.props.popupOpen) != (props.popupOpen)
            || (self.props.tabStop) != (props.tabStop)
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
    ) -> VerdantActionControlActions<'a, 'app> {
        VerdantActionControlActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantActionControlCommand,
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
        command: VerdantActionControlCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantActionControlCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantActionControlCommand::Action17() => {
                let mut changed = false;
                if *&self.props.disabled {
                    return {
                        if changed {
                            cx.notify();
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                {
                    let next = true;
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantActionControlCommand::Action18() => {
                let mut changed = false;
                if !(*&self.field_0) {
                    return {
                        if changed {
                            cx.notify();
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                {
                    let next = false;
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantActionControlCommand::Action19(argument_0) => {
                let mut changed = false;
                let local_1: ::core::primitive::bool;
                {
                    let next = argument_0;
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                if !(argument_0) {
                    local_1 = *&self.field_0;
                } else {
                    local_1 = false;
                }
                if local_1 {
                    {
                        let next = false;
                        changed |= (self.field_0) != (next);
                        self.field_0 = next;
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
            VerdantActionControlCommand::Action20(argument_0) => {
                let mut changed = false;
                let local_1: ::core::primitive::bool;
                {
                    let next = false;
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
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
                if *&self.props.selectable {
                    local_1 = !(*&self.props.selected);
                } else {
                    local_1 = false;
                }
                let local_2: ::core::primitive::bool = local_1;
                {
                    let next = (*&self.field_2)
                        + (::core::primitive::f64::from_bits(0x3ff0000000000000_u64));
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                {
                    let signal = VerdantActionControlSignal::activated(VerdantActionControlData0 {
                        origin: ::std::string::String::from((argument_0).as_str()),
                        selected: local_2,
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
            VerdantActionControlCommand::Action21(argument_0) => {
                let local_1: ::core::primitive::bool;
                if *&self.props.disabled {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                if *&self.props.selectable {
                    local_1 = !(*&self.props.selected);
                } else {
                    local_1 = false;
                }
                let local_2: ::core::primitive::bool = local_1;
                {
                    let signal = VerdantActionControlSignal::contextMenu(VerdantActionControlData0 {
                        origin: ::std::string::String::from((argument_0).as_str()),
                        selected: local_2,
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
            VerdantActionControlCommand::Action22() => {
                if *&self.props.disabled {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantActionControlSignal::submitted(VerdantActionControlData1 {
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
            VerdantActionControlCommand::Action23(argument_0) => {
                if *&self.props.disabled {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantActionControlSignal::navigated(VerdantActionControlData2 {
                        index: argument_0,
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
            VerdantActionControlCommand::Action24() => {
                let mut changed = false;
                {
                    let next = false;
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantActionControlCommand::Action25() => {
                let mut changed = false;
                let local_0: ::core::primitive::bool;
                {
                    let next = false;
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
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
                if *&self.props.selectable {
                    local_0 = !(*&self.props.selected);
                } else {
                    local_0 = false;
                }
                let local_1: ::core::primitive::bool = local_0;
                {
                    let next = (*&self.field_2)
                        + (::core::primitive::f64::from_bits(0x3ff0000000000000_u64));
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                {
                    let signal = VerdantActionControlSignal::activated(VerdantActionControlData0 {
                        origin: ::std::string::String::from("pointer"),
                        selected: local_1,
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
}
impl ::gpui::Render for VerdantActionControl {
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
        //Proto "text region" at "proto-ui-04/src/action-control.proto.ts":4568-4593.
        let text_1 = ::gpui::SharedString::from(
            ::std::string::String::from((&self.props.label).as_str()),
        );
        {
            //Proto "button" at "proto-ui-04/src/action-control.proto.ts":4541-4595.
            let mut node = ::gpui::div()
                .id(("VerdantActionControl", cx.entity_id()))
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
                                        .__pui_submit(VerdantActionControlCommand::Action25(), cx)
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
