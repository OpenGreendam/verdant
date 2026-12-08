///Proto "record" at "proto-ui-04/src/collection-control.proto.ts":2093-2127.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantCollectionControlData0 {
    ///Proto "extend" at "proto-ui-04/src/collection-control.proto.ts":2110-2125.
    pub extend: ::core::primitive::bool,
    ///Proto "index" at "proto-ui-04/src/collection-control.proto.ts":2095-2109.
    pub index: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantCollectionControlData0,
    right: &VerdantCollectionControlData0,
) -> ::core::primitive::bool {
    (left.extend) != (right.extend)
        || ((left.index).to_bits() != (right.index).to_bits())
            && !((left.index).is_nan() && (right.index).is_nan())
}
///Proto "record" at "proto-ui-04/src/collection-control.proto.ts":2277-2313.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantCollectionControlData1 {
    ///Proto "index" at "proto-ui-04/src/collection-control.proto.ts":2279-2293.
    pub index: ::core::primitive::f64,
    ///Proto "selected" at "proto-ui-04/src/collection-control.proto.ts":2294-2311.
    pub selected: ::core::primitive::bool,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_1(
    left: &VerdantCollectionControlData1,
    right: &VerdantCollectionControlData1,
) -> ::core::primitive::bool {
    ((left.index).to_bits() != (right.index).to_bits())
        && !((left.index).is_nan() && (right.index).is_nan())
        || (left.selected) != (right.selected)
}
///Proto "record" at "proto-ui-04/src/collection-control.proto.ts":2386-2438.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantCollectionControlData2 {
    ///Proto "cursor" at "proto-ui-04/src/collection-control.proto.ts":2422-2436.
    pub cursor: ::core::primitive::f64,
    ///Proto "hasIndex" at "proto-ui-04/src/collection-control.proto.ts":2388-2406.
    pub hasIndex: ::core::primitive::bool,
    ///Proto "index" at "proto-ui-04/src/collection-control.proto.ts":2407-2421.
    pub index: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_2(
    left: &VerdantCollectionControlData2,
    right: &VerdantCollectionControlData2,
) -> ::core::primitive::bool {
    ((left.cursor).to_bits() != (right.cursor).to_bits())
        && !((left.cursor).is_nan() && (right.cursor).is_nan())
        || (left.hasIndex) != (right.hasIndex)
        || ((left.index).to_bits() != (right.index).to_bits())
            && !((left.index).is_nan() && (right.index).is_nan())
}
///Proto "record" at "proto-ui-04/src/collection-control.proto.ts":2511-2547.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantCollectionControlData3 {
    ///Proto "index" at "proto-ui-04/src/collection-control.proto.ts":2513-2527.
    pub index: ::core::primitive::f64,
    ///Proto "keyboard" at "proto-ui-04/src/collection-control.proto.ts":2528-2545.
    pub keyboard: ::core::primitive::bool,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_3(
    left: &VerdantCollectionControlData3,
    right: &VerdantCollectionControlData3,
) -> ::core::primitive::bool {
    ((left.index).to_bits() != (right.index).to_bits())
        && !((left.index).is_nan() && (right.index).is_nan())
        || (left.keyboard) != (right.keyboard)
}
///Proto "record" at "proto-ui-04/src/collection-control.proto.ts":2628-2677.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantCollectionControlData4 {
    ///Proto "command" at "proto-ui-04/src/collection-control.proto.ts":2659-2675.
    pub command: ::core::primitive::bool,
    ///Proto "key" at "proto-ui-04/src/collection-control.proto.ts":2630-2642.
    pub key: ::std::string::String,
    ///Proto "shift" at "proto-ui-04/src/collection-control.proto.ts":2643-2658.
    pub shift: ::core::primitive::bool,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_4(
    left: &VerdantCollectionControlData4,
    right: &VerdantCollectionControlData4,
) -> ::core::primitive::bool {
    (left.command) != (right.command) || (left.key) != (right.key)
        || (left.shift) != (right.shift)
}
///Proto "record" at "proto-ui-04/src/collection-control.proto.ts":2748-2769.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantCollectionControlData5 {
    ///Proto "authority" at "proto-ui-04/src/collection-control.proto.ts":2750-2767.
    pub authority: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_5(
    left: &VerdantCollectionControlData5,
    right: &VerdantCollectionControlData5,
) -> ::core::primitive::bool {
    (left.authority) != (right.authority)
}
///Proto "record" at "proto-ui-04/src/collection-control.proto.ts":2820-2837.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantCollectionControlData6 {
    ///Proto "index" at "proto-ui-04/src/collection-control.proto.ts":2822-2835.
    pub index: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_6(
    left: &VerdantCollectionControlData6,
    right: &VerdantCollectionControlData6,
) -> ::core::primitive::bool {
    ((left.index).to_bits() != (right.index).to_bits())
        && !((left.index).is_nan() && (right.index).is_nan())
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantCollectionControlProps {
    ///Proto "mode" at "proto-ui-04/src/collection-control.proto.ts":190-234.
    pub mode: ::std::string::String,
    ///Proto "orientation" at "proto-ui-04/src/collection-control.proto.ts":242-294.
    pub orientation: ::std::string::String,
    ///Proto "label" at "proto-ui-04/src/collection-control.proto.ts":302-340.
    pub label: ::std::string::String,
    ///Proto "propCursor" at "proto-ui-04/src/collection-control.proto.ts":348-390.
    pub propCursor: ::core::primitive::f64,
    ///Proto "count" at "proto-ui-04/src/collection-control.proto.ts":398-435.
    pub count: ::core::primitive::f64,
    ///Proto "disabled" at "proto-ui-04/src/collection-control.proto.ts":443-488.
    pub disabled: ::core::primitive::bool,
    ///Proto "hasExpanded" at "proto-ui-04/src/collection-control.proto.ts":496-544.
    pub hasExpanded: ::core::primitive::bool,
    ///Proto "expandedIndex" at "proto-ui-04/src/collection-control.proto.ts":552-597.
    pub expandedIndex: ::core::primitive::f64,
    ///Proto "authority" at "proto-ui-04/src/collection-control.proto.ts":605-647.
    pub authority: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantCollectionControlProps {
    pub fn new() -> Self {
        Self {
            mode: ::std::string::String::from("listbox"),
            orientation: ::std::string::String::from("vertical"),
            label: ::std::string::String::from(""),
            propCursor: ::core::primitive::f64::from_bits(0x0000000000000000_u64),
            count: ::core::primitive::f64::from_bits(0x0000000000000000_u64),
            disabled: false,
            hasExpanded: false,
            expandedIndex: ::core::primitive::f64::from_bits(0x0000000000000000_u64),
            authority: ::std::string::String::from(""),
        }
    }
}
impl ::core::default::Default for VerdantCollectionControlProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantCollectionControlProjection {
    mode: ::std::string::String,
    orientation: ::std::string::String,
    label: ::std::string::String,
    count: ::core::primitive::f64,
    disabled: ::core::primitive::bool,
    cursor: ::core::primitive::f64,
    focused: ::core::primitive::bool,
    hasExpanded: ::core::primitive::bool,
    expandedIndex: ::core::primitive::f64,
    lastRevealed: ::core::primitive::f64,
    authority: ::std::string::String,
    isMenu: ::core::primitive::bool,
    isTable: ::core::primitive::bool,
    isHorizontal: ::core::primitive::bool,
    isEmpty: ::core::primitive::bool,
}
#[allow(non_snake_case)]
impl VerdantCollectionControlProjection {
    ///Proto "mode" at "proto-ui-04/src/collection-control.proto.ts":1344-1380.
    pub fn mode(&self) -> &::core::primitive::str {
        self.mode.as_str()
    }
    ///Proto "orientation" at "proto-ui-04/src/collection-control.proto.ts":1386-1436.
    pub fn orientation(&self) -> &::core::primitive::str {
        self.orientation.as_str()
    }
    ///Proto "label" at "proto-ui-04/src/collection-control.proto.ts":1442-1480.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "count" at "proto-ui-04/src/collection-control.proto.ts":1486-1524.
    pub fn count(&self) -> ::core::primitive::f64 {
        self.count
    }
    ///Proto "disabled" at "proto-ui-04/src/collection-control.proto.ts":1530-1574.
    pub fn disabled(&self) -> ::core::primitive::bool {
        self.disabled
    }
    ///Proto "cursor" at "proto-ui-04/src/collection-control.proto.ts":1580-1614.
    pub fn cursor(&self) -> ::core::primitive::f64 {
        self.cursor
    }
    ///Proto "focused" at "proto-ui-04/src/collection-control.proto.ts":1620-1656.
    pub fn focused(&self) -> ::core::primitive::bool {
        self.focused
    }
    ///Proto "hasExpanded" at "proto-ui-04/src/collection-control.proto.ts":1662-1712.
    pub fn hasExpanded(&self) -> ::core::primitive::bool {
        self.hasExpanded
    }
    ///Proto "expandedIndex" at "proto-ui-04/src/collection-control.proto.ts":1718-1772.
    pub fn expandedIndex(&self) -> ::core::primitive::f64 {
        self.expandedIndex
    }
    ///Proto "lastRevealed" at "proto-ui-04/src/collection-control.proto.ts":1778-1824.
    pub fn lastRevealed(&self) -> ::core::primitive::f64 {
        self.lastRevealed
    }
    ///Proto "authority" at "proto-ui-04/src/collection-control.proto.ts":1830-1876.
    pub fn authority(&self) -> &::core::primitive::str {
        self.authority.as_str()
    }
    ///Proto "isMenu" at "proto-ui-04/src/collection-control.proto.ts":1882-1916.
    pub fn isMenu(&self) -> ::core::primitive::bool {
        self.isMenu
    }
    ///Proto "isTable" at "proto-ui-04/src/collection-control.proto.ts":1922-1958.
    pub fn isTable(&self) -> ::core::primitive::bool {
        self.isTable
    }
    ///Proto "isHorizontal" at "proto-ui-04/src/collection-control.proto.ts":1964-2010.
    pub fn isHorizontal(&self) -> ::core::primitive::bool {
        self.isHorizontal
    }
    ///Proto "isEmpty" at "proto-ui-04/src/collection-control.proto.ts":2016-2052.
    pub fn isEmpty(&self) -> ::core::primitive::bool {
        self.isEmpty
    }
}
///Proto "VerdantCollectionControl" at "proto-ui-04/src/collection-control.proto.ts":76-6522. Authored prototype "verdant-collection-control".
#[allow(non_camel_case_types)]
pub struct VerdantCollectionControl {
    props: VerdantCollectionControlProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantCollectionControlProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    field_0: ::core::primitive::f64,
    field_1: ::core::primitive::bool,
    field_2: ::core::primitive::f64,
    publication: ::proto_ui_gpui_support::PublicationQueue<
        VerdantCollectionControlCommand,
    >,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantCollectionControlSignal {
    ///Proto "selected" at "proto-ui-04/src/collection-control.proto.ts":2076-2140.
    selected(VerdantCollectionControlData0),
    ///Proto "activated" at "proto-ui-04/src/collection-control.proto.ts":2164-2229.
    activated(VerdantCollectionControlData0),
    ///Proto "selectionChanged" at "proto-ui-04/src/collection-control.proto.ts":2260-2346.
    selectionChanged(VerdantCollectionControlData1),
    ///Proto "expanded" at "proto-ui-04/src/collection-control.proto.ts":2369-2463.
    expanded(VerdantCollectionControlData2),
    ///Proto "contextRequested" at "proto-ui-04/src/collection-control.proto.ts":2494-2580.
    contextRequested(VerdantCollectionControlData3),
    ///Proto "commandRequested" at "proto-ui-04/src/collection-control.proto.ts":2611-2710.
    commandRequested(VerdantCollectionControlData4),
    ///Proto "closed" at "proto-ui-04/src/collection-control.proto.ts":2731-2780.
    closed(VerdantCollectionControlData5),
    ///Proto "revealed" at "proto-ui-04/src/collection-control.proto.ts":2803-2850.
    revealed(VerdantCollectionControlData6),
}
impl ::gpui::EventEmitter<VerdantCollectionControlSignal> for VerdantCollectionControl {}
impl ::gpui::EventEmitter<::proto_ui_gpui_support::SegmentFailure>
for VerdantCollectionControl {}
#[allow(non_camel_case_types)]
pub struct VerdantCollectionControlActions<'a, 'app> {
    owner: &'a mut VerdantCollectionControl,
    cx: &'a mut ::gpui::Context<'app, VerdantCollectionControl>,
}
#[allow(non_snake_case)]
impl VerdantCollectionControlActions<'_, '_> {
    ///Proto "syncCursor" at "proto-ui-04/src/collection-control.proto.ts":2876-2963.
    pub fn syncCursor(
        &mut self,
        index: ::core::primitive::f64,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (index,),
            |view, cx, (argument_0,)| {
                view
                    .__pui_submit(
                        VerdantCollectionControlCommand::Action18(argument_0),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "reconcile" at "proto-ui-04/src/collection-control.proto.ts":2988-3079.
    pub fn reconcile(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| {
                view.__pui_submit(VerdantCollectionControlCommand::Action19(), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "setFocused" at "proto-ui-04/src/collection-control.proto.ts":3105-3206.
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
                        VerdantCollectionControlCommand::Action20(argument_0),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "select" at "proto-ui-04/src/collection-control.proto.ts":3228-3689.
    pub fn select(
        &mut self,
        index: ::core::primitive::f64,
        extend: ::core::primitive::bool,
        authority: ::std::string::String,
        withReveal: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (index, extend, authority, withReveal),
            |view, cx, (argument_0, argument_1, argument_2, argument_3)| {
                view
                    .__pui_submit(
                        VerdantCollectionControlCommand::Action21(
                            argument_0,
                            argument_1,
                            argument_2,
                            argument_3,
                        ),
                        cx,
                    )
            },
            |failure, cx| cx.emit(failure),
        )
    }
    ///Proto "choose" at "proto-ui-04/src/collection-control.proto.ts":3711-4082.
    pub fn choose(
        &mut self,
        index: ::core::primitive::f64,
        extend: ::core::primitive::bool,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (index, extend, authority),
            |view, cx, (argument_0, argument_1, argument_2)| {
                view
                    .__pui_submit(
                        VerdantCollectionControlCommand::Action22(
                            argument_0,
                            argument_1,
                            argument_2,
                        ),
                        cx,
                    )
            },
            |failure, cx| cx.emit(failure),
        )
    }
    ///Proto "activate" at "proto-ui-04/src/collection-control.proto.ts":4106-4400.
    pub fn activate(
        &mut self,
        index: ::core::primitive::f64,
        extend: ::core::primitive::bool,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (index, extend, authority),
            |view, cx, (argument_0, argument_1, argument_2)| {
                view
                    .__pui_submit(
                        VerdantCollectionControlCommand::Action23(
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
    ///Proto "chooseSelection" at "proto-ui-04/src/collection-control.proto.ts":4431-4789.
    pub fn chooseSelection(
        &mut self,
        index: ::core::primitive::f64,
        isSelected: ::core::primitive::bool,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (index, isSelected, authority),
            |view, cx, (argument_0, argument_1, argument_2)| {
                view
                    .__pui_submit(
                        VerdantCollectionControlCommand::Action24(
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
    ///Proto "expand" at "proto-ui-04/src/collection-control.proto.ts":4811-5083.
    pub fn expand(
        &mut self,
        hasIndex: ::core::primitive::bool,
        index: ::core::primitive::f64,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (hasIndex, index, authority),
            |view, cx, (argument_0, argument_1, argument_2)| {
                view
                    .__pui_submit(
                        VerdantCollectionControlCommand::Action25(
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
    ///Proto "dismiss" at "proto-ui-04/src/collection-control.proto.ts":5106-5288.
    pub fn dismiss(
        &mut self,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (authority,),
            |view, cx, (argument_0,)| {
                view
                    .__pui_submit(
                        VerdantCollectionControlCommand::Action26(argument_0),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "contextAt" at "proto-ui-04/src/collection-control.proto.ts":5313-5619.
    pub fn contextAt(
        &mut self,
        index: ::core::primitive::f64,
        keyboard: ::core::primitive::bool,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (index, keyboard, authority),
            |view, cx, (argument_0, argument_1, argument_2)| {
                view
                    .__pui_submit(
                        VerdantCollectionControlCommand::Action27(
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
    ///Proto "command" at "proto-ui-04/src/collection-control.proto.ts":5642-5928.
    pub fn command(
        &mut self,
        key: ::std::string::String,
        shift: ::core::primitive::bool,
        isCommand: ::core::primitive::bool,
        authority: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (key, shift, isCommand, authority),
            |view, cx, (argument_0, argument_1, argument_2, argument_3)| {
                view
                    .__pui_submit(
                        VerdantCollectionControlCommand::Action28(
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
}
#[allow(non_camel_case_types)]
enum VerdantCollectionControlCommand {
    Props(VerdantCollectionControlProps),
    Action18(::core::primitive::f64),
    Action19(),
    Action20(::core::primitive::bool),
    Action21(
        ::core::primitive::f64,
        ::core::primitive::bool,
        ::std::string::String,
        ::core::primitive::bool,
    ),
    Action22(::core::primitive::f64, ::core::primitive::bool, ::std::string::String),
    Action23(::core::primitive::f64, ::core::primitive::bool, ::std::string::String),
    Action24(::core::primitive::f64, ::core::primitive::bool, ::std::string::String),
    Action25(::core::primitive::bool, ::core::primitive::f64, ::std::string::String),
    Action26(::std::string::String),
    Action27(::core::primitive::f64, ::core::primitive::bool, ::std::string::String),
    Action28(
        ::std::string::String,
        ::core::primitive::bool,
        ::core::primitive::bool,
        ::std::string::String,
    ),
}
#[allow(non_snake_case)]
impl VerdantCollectionControl {
    ///Proto "select" at "proto-ui-04/src/collection-control.proto.ts":3228-3689.
    #[allow(unused_variables)]
    fn __pui_f21_b0(
        argument_0: ::core::primitive::f64,
        argument_1: ::core::primitive::bool,
        argument_2: &::core::primitive::str,
        argument_3: ::core::primitive::bool,
        input_p5: &::core::primitive::bool,
        input_p8: &::std::string::String,
        input_p4: &::core::primitive::f64,
        pending_0: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::f64,
        >,
        pending_1: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_2: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::f64,
        >,
        signals: &mut ::std::vec::Vec<VerdantCollectionControlSignal>,
    ) -> ::core::result::Result<(), ::proto_ui_gpui_support::SegmentFailure> {
        let local_4: ::core::primitive::bool;
        if *input_p5 {
            local_4 = true;
        } else {
            local_4 = !(((input_p8).as_str()) == (argument_2));
        }
        if local_4 {
            return ::core::result::Result::Ok(());
        }
        if (*input_p4) == (::core::primitive::f64::from_bits(0x0000000000000000_u64)) {
            return ::core::result::Result::Ok(());
        }
        {
            let next = argument_0;
            pending_0.write(next);
        }
        signals
            .push(
                VerdantCollectionControlSignal::selected(VerdantCollectionControlData0 {
                    index: argument_0,
                    extend: argument_1,
                }),
            );
        if argument_3 {
            {
                let next = argument_0;
                pending_2.write(next);
            }
            signals
                .push(
                    VerdantCollectionControlSignal::revealed(VerdantCollectionControlData6 {
                        index: argument_0,
                    }),
                );
            ::core::result::Result::Ok(())
        } else {
            ::core::result::Result::Ok(())
        }
    }
    ///Proto "choose" at "proto-ui-04/src/collection-control.proto.ts":3711-4082.
    #[allow(unused_variables)]
    fn __pui_f22_b0(
        argument_0: ::core::primitive::f64,
        argument_1: ::core::primitive::bool,
        argument_2: &::core::primitive::str,
        input_p5: &::core::primitive::bool,
        input_p8: &::std::string::String,
        input_p4: &::core::primitive::f64,
        pending_0: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::f64,
        >,
        pending_1: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_2: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::f64,
        >,
        signals: &mut ::std::vec::Vec<VerdantCollectionControlSignal>,
    ) -> ::core::result::Result<(), ::proto_ui_gpui_support::SegmentFailure> {
        let local_3: ::core::primitive::bool;
        if *input_p5 {
            local_3 = true;
        } else {
            local_3 = !(((input_p8).as_str()) == (argument_2));
        }
        if local_3 {
            return ::core::result::Result::Ok(());
        }
        if (*input_p4) == (::core::primitive::f64::from_bits(0x0000000000000000_u64)) {
            return ::core::result::Result::Ok(());
        }
        {
            let next = argument_0;
            pending_0.write(next);
        }
        signals
            .push(
                VerdantCollectionControlSignal::selected(VerdantCollectionControlData0 {
                    index: argument_0,
                    extend: argument_1,
                }),
            );
        signals
            .push(
                VerdantCollectionControlSignal::activated(VerdantCollectionControlData0 {
                    index: argument_0,
                    extend: argument_1,
                }),
            );
        ::core::result::Result::Ok(())
    }
    pub fn new(props: VerdantCollectionControlProps) -> Self {
        let field_0 = *&props.propCursor;
        let field_1 = false;
        let field_2 = ::core::primitive::f64::from_bits(0xbff0000000000000_u64);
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
            &VerdantCollectionControlProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantCollectionControlProjection {
        VerdantCollectionControlProjection {
            mode: ::std::string::String::from((&self.props.mode).as_str()),
            orientation: ::std::string::String::from((&self.props.orientation).as_str()),
            label: ::std::string::String::from((&self.props.label).as_str()),
            count: *&self.props.count,
            disabled: *&self.props.disabled,
            cursor: *&self.field_0,
            focused: *&self.field_1,
            hasExpanded: *&self.props.hasExpanded,
            expandedIndex: *&self.props.expandedIndex,
            lastRevealed: *&self.field_2,
            authority: ::std::string::String::from((&self.props.authority).as_str()),
            isMenu: ((&self.props.mode).as_str()) == ("menu"),
            isTable: ((&self.props.mode).as_str()) == ("table"),
            isHorizontal: ((&self.props.orientation).as_str()) == ("horizontal"),
            isEmpty: (*&self.props.count)
                == (::core::primitive::f64::from_bits(0x0000000000000000_u64)),
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantCollectionControlProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantCollectionControlCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantCollectionControlProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.mode) != (props.mode)
            || (self.props.orientation) != (props.orientation)
            || (self.props.label) != (props.label)
            || ((self.props.count).to_bits() != (props.count).to_bits())
                && !((self.props.count).is_nan() && (props.count).is_nan())
            || (self.props.disabled) != (props.disabled)
            || (self.props.hasExpanded) != (props.hasExpanded)
            || ((self.props.expandedIndex).to_bits() != (props.expandedIndex).to_bits())
                && !((self.props.expandedIndex).is_nan()
                    && (props.expandedIndex).is_nan())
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
    ) -> VerdantCollectionControlActions<'a, 'app> {
        VerdantCollectionControlActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantCollectionControlCommand,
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
        command: VerdantCollectionControlCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantCollectionControlCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantCollectionControlCommand::Action18(argument_0) => {
                let mut changed = false;
                {
                    let next = argument_0;
                    changed
                        |= ((self.field_0).to_bits() != (next).to_bits())
                            && !((self.field_0).is_nan() && (next).is_nan());
                    self.field_0 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantCollectionControlCommand::Action19() => {
                let mut changed = false;
                {
                    let next = *&self.props.propCursor;
                    changed
                        |= ((self.field_0).to_bits() != (next).to_bits())
                            && !((self.field_0).is_nan() && (next).is_nan());
                    self.field_0 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantCollectionControlCommand::Action20(argument_0) => {
                let mut changed = false;
                {
                    let next = argument_0;
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantCollectionControlCommand::Action21(
                argument_0,
                argument_1,
                argument_2,
                argument_3,
            ) => {
                let mut pending_0 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_0,
                );
                let mut pending_1 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_1,
                );
                let mut pending_2 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_2,
                );
                let mut signals = ::std::vec::Vec::new();
                if let ::core::result::Result::Err(failure) = Self::__pui_f21_b0(
                    argument_0,
                    argument_1,
                    (argument_2).as_str(),
                    argument_3,
                    &self.props.disabled,
                    &self.props.authority,
                    &self.props.count,
                    &mut pending_0,
                    &mut pending_1,
                    &mut pending_2,
                    &mut signals,
                ) {
                    return ::proto_ui_gpui_support::ActionOutcome::Failed(failure);
                }
                let mut changed = false;
                if let ::core::option::Option::Some(next) = pending_0.finish() {
                    changed
                        |= ((self.field_0).to_bits() != (next).to_bits())
                            && !((self.field_0).is_nan() && (next).is_nan());
                    self.field_0 = next;
                }
                if let ::core::option::Option::Some(next) = pending_1.finish() {
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                if let ::core::option::Option::Some(next) = pending_2.finish() {
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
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
            VerdantCollectionControlCommand::Action22(
                argument_0,
                argument_1,
                argument_2,
            ) => {
                let mut pending_0 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_0,
                );
                let mut pending_1 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_1,
                );
                let mut pending_2 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_2,
                );
                let mut signals = ::std::vec::Vec::new();
                if let ::core::result::Result::Err(failure) = Self::__pui_f22_b0(
                    argument_0,
                    argument_1,
                    (argument_2).as_str(),
                    &self.props.disabled,
                    &self.props.authority,
                    &self.props.count,
                    &mut pending_0,
                    &mut pending_1,
                    &mut pending_2,
                    &mut signals,
                ) {
                    return ::proto_ui_gpui_support::ActionOutcome::Failed(failure);
                }
                let mut changed = false;
                if let ::core::option::Option::Some(next) = pending_0.finish() {
                    changed
                        |= ((self.field_0).to_bits() != (next).to_bits())
                            && !((self.field_0).is_nan() && (next).is_nan());
                    self.field_0 = next;
                }
                if let ::core::option::Option::Some(next) = pending_1.finish() {
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                if let ::core::option::Option::Some(next) = pending_2.finish() {
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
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
            VerdantCollectionControlCommand::Action23(
                argument_0,
                argument_1,
                argument_2,
            ) => {
                let local_3: ::core::primitive::bool;
                if *&self.props.disabled {
                    local_3 = true;
                } else {
                    local_3 = !(((&self.props.authority).as_str())
                        == ((argument_2).as_str()));
                }
                if local_3 {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                if (*&self.props.count)
                    == (::core::primitive::f64::from_bits(0x0000000000000000_u64))
                {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantCollectionControlSignal::activated(VerdantCollectionControlData0 {
                        index: argument_0,
                        extend: argument_1,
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
            VerdantCollectionControlCommand::Action24(
                argument_0,
                argument_1,
                argument_2,
            ) => {
                let mut changed = false;
                let local_3: ::core::primitive::bool;
                if *&self.props.disabled {
                    local_3 = true;
                } else {
                    local_3 = !(((&self.props.authority).as_str())
                        == ((argument_2).as_str()));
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
                if (*&self.props.count)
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
                        |= ((self.field_0).to_bits() != (next).to_bits())
                            && !((self.field_0).is_nan() && (next).is_nan());
                    self.field_0 = next;
                }
                {
                    let signal = VerdantCollectionControlSignal::selectionChanged(VerdantCollectionControlData1 {
                        index: argument_0,
                        selected: argument_1,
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
            VerdantCollectionControlCommand::Action25(
                argument_0,
                argument_1,
                argument_2,
            ) => {
                let local_3: ::core::primitive::bool;
                if *&self.props.disabled {
                    local_3 = true;
                } else {
                    local_3 = !(((&self.props.authority).as_str())
                        == ((argument_2).as_str()));
                }
                if local_3 {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantCollectionControlSignal::expanded(VerdantCollectionControlData2 {
                        hasIndex: argument_0,
                        index: argument_1,
                        cursor: *&self.field_0,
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
            VerdantCollectionControlCommand::Action26(argument_0) => {
                let local_1: ::core::primitive::bool;
                if *&self.props.disabled {
                    local_1 = true;
                } else {
                    local_1 = !(((&self.props.authority).as_str())
                        == ((argument_0).as_str()));
                }
                if local_1 {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantCollectionControlSignal::closed(VerdantCollectionControlData5 {
                        authority: ::std::string::String::from((argument_0).as_str()),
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
            VerdantCollectionControlCommand::Action27(
                argument_0,
                argument_1,
                argument_2,
            ) => {
                let local_3: ::core::primitive::bool;
                if *&self.props.disabled {
                    local_3 = true;
                } else {
                    local_3 = !(((&self.props.authority).as_str())
                        == ((argument_2).as_str()));
                }
                if local_3 {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                if (*&self.props.count)
                    == (::core::primitive::f64::from_bits(0x0000000000000000_u64))
                {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantCollectionControlSignal::contextRequested(VerdantCollectionControlData3 {
                        index: argument_0,
                        keyboard: argument_1,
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
            VerdantCollectionControlCommand::Action28(
                argument_0,
                argument_1,
                argument_2,
                argument_3,
            ) => {
                let local_4: ::core::primitive::bool;
                if *&self.props.disabled {
                    local_4 = true;
                } else {
                    local_4 = !(((&self.props.authority).as_str())
                        == ((argument_3).as_str()));
                }
                if local_4 {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantCollectionControlSignal::commandRequested(VerdantCollectionControlData4 {
                        key: ::std::string::String::from((argument_0).as_str()),
                        shift: argument_1,
                        command: argument_2,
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
        }
    }
}
impl ::gpui::Render for VerdantCollectionControl {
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
        //Proto "text region" at "proto-ui-04/src/collection-control.proto.ts":6486-6511.
        let text_1 = ::gpui::SharedString::from(
            ::std::string::String::from((&self.props.label).as_str()),
        );
        {
            //Proto "div" at "proto-ui-04/src/collection-control.proto.ts":6462-6513.
            let mut node = ::gpui::div();
            if let ::core::option::Option::Some(appearance) = &self.appearance {
                appearance(&self.projection(), node.style());
            }
            node = node
                .child(
                    ::gpui::Text::new(
                        ("VerdantCollectionControl/1", cx.entity_id()).into(),
                        text_1,
                    ),
                );
            node
        }
    }
}
