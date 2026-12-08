///Proto "record" at "proto-ui-04/src/graph-point.proto.ts":1873-1894.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantGraphPointData0 {
    ///Proto "authority" at "proto-ui-04/src/graph-point.proto.ts":1875-1892.
    pub authority: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantGraphPointData0,
    right: &VerdantGraphPointData0,
) -> ::core::primitive::bool {
    (left.authority) != (right.authority)
}
///Proto "record" at "proto-ui-04/src/graph-point.proto.ts":1951-1994.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantGraphPointData1 {
    ///Proto "authority" at "proto-ui-04/src/graph-point.proto.ts":1975-1992.
    pub authority: ::std::string::String,
    ///Proto "x" at "proto-ui-04/src/graph-point.proto.ts":1953-1963.
    pub x: ::core::primitive::f64,
    ///Proto "y" at "proto-ui-04/src/graph-point.proto.ts":1964-1974.
    pub y: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_1(
    left: &VerdantGraphPointData1,
    right: &VerdantGraphPointData1,
) -> ::core::primitive::bool {
    (left.authority) != (right.authority)
        || ((left.x).to_bits() != (right.x).to_bits())
            && !((left.x).is_nan() && (right.x).is_nan())
        || ((left.y).to_bits() != (right.y).to_bits())
            && !((left.y).is_nan() && (right.y).is_nan())
}
///Proto "record" at "proto-ui-04/src/graph-point.proto.ts":2054-2142.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantGraphPointData2 {
    ///Proto "authority" at "proto-ui-04/src/graph-point.proto.ts":2118-2136.
    pub authority: ::std::string::String,
    ///Proto "reset" at "proto-ui-04/src/graph-point.proto.ts":2096-2111.
    pub reset: ::core::primitive::bool,
    ///Proto "x" at "proto-ui-04/src/graph-point.proto.ts":2062-2072.
    pub x: ::core::primitive::f64,
    ///Proto "y" at "proto-ui-04/src/graph-point.proto.ts":2079-2089.
    pub y: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_2(
    left: &VerdantGraphPointData2,
    right: &VerdantGraphPointData2,
) -> ::core::primitive::bool {
    (left.authority) != (right.authority) || (left.reset) != (right.reset)
        || ((left.x).to_bits() != (right.x).to_bits())
            && !((left.x).is_nan() && (right.x).is_nan())
        || ((left.y).to_bits() != (right.y).to_bits())
            && !((left.y).is_nan() && (right.y).is_nan())
}
///Proto "record" at "proto-ui-04/src/graph-point.proto.ts":2207-2244.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantGraphPointData3 {
    ///Proto "authority" at "proto-ui-04/src/graph-point.proto.ts":2209-2227.
    pub authority: ::std::string::String,
    ///Proto "reason" at "proto-ui-04/src/graph-point.proto.ts":2228-2242.
    pub reason: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_3(
    left: &VerdantGraphPointData3,
    right: &VerdantGraphPointData3,
) -> ::core::primitive::bool {
    (left.authority) != (right.authority) || (left.reason) != (right.reason)
}
///Proto "record" at "proto-ui-04/src/graph-point.proto.ts":2400-2435.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantGraphPointData4 {
    ///Proto "authority" at "proto-ui-04/src/graph-point.proto.ts":2416-2433.
    pub authority: ::std::string::String,
    ///Proto "axis" at "proto-ui-04/src/graph-point.proto.ts":2402-2415.
    pub axis: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_4(
    left: &VerdantGraphPointData4,
    right: &VerdantGraphPointData4,
) -> ::core::primitive::bool {
    (left.authority) != (right.authority) || (left.axis) != (right.axis)
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantGraphPointProps {
    ///Proto "label" at "proto-ui-04/src/graph-point.proto.ts":183-221.
    pub label: ::std::string::String,
    ///Proto "x" at "proto-ui-04/src/graph-point.proto.ts":229-264.
    pub x: ::core::primitive::f64,
    ///Proto "y" at "proto-ui-04/src/graph-point.proto.ts":272-307.
    pub y: ::core::primitive::f64,
    ///Proto "hasX" at "proto-ui-04/src/graph-point.proto.ts":315-355.
    pub hasX: ::core::primitive::bool,
    ///Proto "hasY" at "proto-ui-04/src/graph-point.proto.ts":363-403.
    pub hasY: ::core::primitive::bool,
    ///Proto "disabled" at "proto-ui-04/src/graph-point.proto.ts":411-456.
    pub disabled: ::core::primitive::bool,
    ///Proto "authority" at "proto-ui-04/src/graph-point.proto.ts":464-506.
    pub authority: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantGraphPointProps {
    pub fn new() -> Self {
        Self {
            label: ::std::string::String::from(""),
            x: ::core::primitive::f64::from_bits(0x3fe0000000000000_u64),
            y: ::core::primitive::f64::from_bits(0x3fe0000000000000_u64),
            hasX: true,
            hasY: true,
            disabled: false,
            authority: ::std::string::String::from(""),
        }
    }
}
impl ::core::default::Default for VerdantGraphPointProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantGraphPointProjection {
    label: ::std::string::String,
    x: ::core::primitive::f64,
    y: ::core::primitive::f64,
    hasX: ::core::primitive::bool,
    hasY: ::core::primitive::bool,
    disabled: ::core::primitive::bool,
    authority: ::std::string::String,
    phase: ::std::string::String,
    previewX: ::core::primitive::f64,
    previewY: ::core::primitive::f64,
    axis: ::std::string::String,
    focused: ::core::primitive::bool,
    active: ::core::primitive::bool,
    activeValue: ::core::primitive::f64,
}
#[allow(non_snake_case)]
impl VerdantGraphPointProjection {
    ///Proto "label" at "proto-ui-04/src/graph-point.proto.ts":1242-1280.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "x" at "proto-ui-04/src/graph-point.proto.ts":1286-1316.
    pub fn x(&self) -> ::core::primitive::f64 {
        self.x
    }
    ///Proto "y" at "proto-ui-04/src/graph-point.proto.ts":1322-1352.
    pub fn y(&self) -> ::core::primitive::f64 {
        self.y
    }
    ///Proto "hasX" at "proto-ui-04/src/graph-point.proto.ts":1358-1394.
    pub fn hasX(&self) -> ::core::primitive::bool {
        self.hasX
    }
    ///Proto "hasY" at "proto-ui-04/src/graph-point.proto.ts":1400-1436.
    pub fn hasY(&self) -> ::core::primitive::bool {
        self.hasY
    }
    ///Proto "disabled" at "proto-ui-04/src/graph-point.proto.ts":1442-1486.
    pub fn disabled(&self) -> ::core::primitive::bool {
        self.disabled
    }
    ///Proto "authority" at "proto-ui-04/src/graph-point.proto.ts":1492-1538.
    pub fn authority(&self) -> &::core::primitive::str {
        self.authority.as_str()
    }
    ///Proto "phase" at "proto-ui-04/src/graph-point.proto.ts":1544-1576.
    pub fn phase(&self) -> &::core::primitive::str {
        self.phase.as_str()
    }
    ///Proto "previewX" at "proto-ui-04/src/graph-point.proto.ts":1582-1620.
    pub fn previewX(&self) -> ::core::primitive::f64 {
        self.previewX
    }
    ///Proto "previewY" at "proto-ui-04/src/graph-point.proto.ts":1626-1664.
    pub fn previewY(&self) -> ::core::primitive::f64 {
        self.previewY
    }
    ///Proto "axis" at "proto-ui-04/src/graph-point.proto.ts":1670-1700.
    pub fn axis(&self) -> &::core::primitive::str {
        self.axis.as_str()
    }
    ///Proto "focused" at "proto-ui-04/src/graph-point.proto.ts":1706-1742.
    pub fn focused(&self) -> ::core::primitive::bool {
        self.focused
    }
    ///Proto "active" at "proto-ui-04/src/graph-point.proto.ts":1748-1782.
    pub fn active(&self) -> ::core::primitive::bool {
        self.active
    }
    ///Proto "activeValue" at "proto-ui-04/src/graph-point.proto.ts":1788-1832.
    pub fn activeValue(&self) -> ::core::primitive::f64 {
        self.activeValue
    }
}
///Proto "VerdantGraphPoint" at "proto-ui-04/src/graph-point.proto.ts":76-6042. Authored prototype "verdant-graph-point".
#[allow(non_camel_case_types)]
pub struct VerdantGraphPoint {
    props: VerdantGraphPointProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantGraphPointProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    field_0: ::std::string::String,
    field_1: ::core::primitive::f64,
    field_2: ::core::primitive::f64,
    field_3: ::std::string::String,
    field_4: ::core::primitive::bool,
    publication: ::proto_ui_gpui_support::PublicationQueue<VerdantGraphPointCommand>,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantGraphPointSignal {
    ///Proto "selected" at "proto-ui-04/src/graph-point.proto.ts":1856-1907.
    selected(VerdantGraphPointData0),
    ///Proto "valuePreview" at "proto-ui-04/src/graph-point.proto.ts":1934-2011.
    valuePreview(VerdantGraphPointData1),
    ///Proto "valueCommit" at "proto-ui-04/src/graph-point.proto.ts":2037-2158.
    valueCommit(VerdantGraphPointData2),
    ///Proto "interactionCancel" at "proto-ui-04/src/graph-point.proto.ts":2190-2278.
    interactionCancel(VerdantGraphPointData3),
    ///Proto "contextMenu" at "proto-ui-04/src/graph-point.proto.ts":2304-2358.
    contextMenu(VerdantGraphPointData0),
    ///Proto "exactEntry" at "proto-ui-04/src/graph-point.proto.ts":2383-2450.
    exactEntry(VerdantGraphPointData4),
}
impl ::gpui::EventEmitter<VerdantGraphPointSignal> for VerdantGraphPoint {}
impl ::gpui::EventEmitter<::proto_ui_gpui_support::SegmentFailure>
for VerdantGraphPoint {}
#[allow(non_camel_case_types)]
pub struct VerdantGraphPointActions<'a, 'app> {
    owner: &'a mut VerdantGraphPoint,
    cx: &'a mut ::gpui::Context<'app, VerdantGraphPoint>,
}
#[allow(non_snake_case)]
impl VerdantGraphPointActions<'_, '_> {
    ///Proto "begin" at "proto-ui-04/src/graph-point.proto.ts":2471-2996.
    pub fn begin(
        &mut self,
        reset: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (reset,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantGraphPointCommand::Action20(argument_0), cx)
            },
            |failure, cx| cx.emit(failure),
        )
    }
    ///Proto "preview" at "proto-ui-04/src/graph-point.proto.ts":3019-3524.
    pub fn preview(
        &mut self,
        nextX: ::core::primitive::f64,
        nextY: ::core::primitive::f64,
        crossedThreshold: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextX, nextY, crossedThreshold),
            |view, cx, (argument_0, argument_1, argument_2)| {
                view
                    .__pui_submit(
                        VerdantGraphPointCommand::Action21(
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
    ///Proto "propose" at "proto-ui-04/src/graph-point.proto.ts":3547-3888.
    pub fn propose(
        &mut self,
        nextX: ::core::primitive::f64,
        nextY: ::core::primitive::f64,
        reset: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextX, nextY, reset),
            |view, cx, (argument_0, argument_1, argument_2)| {
                view
                    .__pui_submit(
                        VerdantGraphPointCommand::Action22(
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
    ///Proto "cancel" at "proto-ui-04/src/graph-point.proto.ts":3910-4248.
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
                view.__pui_submit(VerdantGraphPointCommand::Action23(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "switchAxis" at "proto-ui-04/src/graph-point.proto.ts":4274-4463.
    pub fn switchAxis(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| view.__pui_submit(VerdantGraphPointCommand::Action24(), cx),
            |_, _| {},
        )
    }
    ///Proto "setAxis" at "proto-ui-04/src/graph-point.proto.ts":4486-4737.
    pub fn setAxis(
        &mut self,
        nextAxis: ::std::string::String,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextAxis,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantGraphPointCommand::Action25(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "syncIdle" at "proto-ui-04/src/graph-point.proto.ts":4761-4934.
    pub fn syncIdle(
        &mut self,
        bx: ::core::primitive::f64,
        by: ::core::primitive::f64,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (bx, by),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantGraphPointCommand::Action26(argument_0, argument_1),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "requestContextMenu" at "proto-ui-04/src/graph-point.proto.ts":4968-5131.
    pub fn requestContextMenu(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| view.__pui_submit(VerdantGraphPointCommand::Action27(), cx),
            |_, _| {},
        )
    }
    ///Proto "requestExactEntry" at "proto-ui-04/src/graph-point.proto.ts":5164-5346.
    pub fn requestExactEntry(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| view.__pui_submit(VerdantGraphPointCommand::Action28(), cx),
            |_, _| {},
        )
    }
    ///Proto "setFocused" at "proto-ui-04/src/graph-point.proto.ts":5372-5473.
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
                view.__pui_submit(VerdantGraphPointCommand::Action29(argument_0), cx)
            },
            |_, _| {},
        )
    }
}
#[allow(non_camel_case_types)]
enum VerdantGraphPointCommand {
    Props(VerdantGraphPointProps),
    Action20(::core::primitive::bool),
    Action21(::core::primitive::f64, ::core::primitive::f64, ::core::primitive::bool),
    Action22(::core::primitive::f64, ::core::primitive::f64, ::core::primitive::bool),
    Action23(::std::string::String),
    Action24(),
    Action25(::std::string::String),
    Action26(::core::primitive::f64, ::core::primitive::f64),
    Action27(),
    Action28(),
    Action29(::core::primitive::bool),
}
#[allow(non_snake_case)]
impl VerdantGraphPoint {
    ///Proto "axis" at "proto-ui-04/src/graph-point.proto.ts":866-922.
    #[allow(unused_variables)]
    fn __pui_f17_b0(input_p4: &::core::primitive::bool) -> ::std::string::String {
        if *input_p4 {
            return ::std::string::String::from("y");
        }
        ::std::string::String::from("x")
    }
    ///Proto "activeValue" at "proto-ui-04/src/graph-point.proto.ts":1123-1235.
    #[allow(unused_variables)]
    fn __pui_f19_b0(
        input_f3: &::std::string::String,
        input_f1: &::core::primitive::f64,
        input_f2: &::core::primitive::f64,
    ) -> ::core::primitive::f64 {
        if ((input_f3).as_str()) == ("x") {
            return *input_f1;
        }
        *input_f2
    }
    ///Proto "begin" at "proto-ui-04/src/graph-point.proto.ts":2471-2996.
    #[allow(unused_variables)]
    fn __pui_f20_b0(
        argument_0: ::core::primitive::bool,
        input_p5: &::core::primitive::bool,
        input_p6: &::std::string::String,
        input_p1: &::core::primitive::f64,
        input_p2: &::core::primitive::f64,
        pending_0: &mut ::proto_ui_gpui_support::PendingWrite<'_, ::std::string::String>,
        pending_1: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::f64,
        >,
        pending_2: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::f64,
        >,
        pending_3: &mut ::proto_ui_gpui_support::PendingWrite<'_, ::std::string::String>,
        pending_4: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        signals: &mut ::std::vec::Vec<VerdantGraphPointSignal>,
    ) -> ::core::result::Result<(), ::proto_ui_gpui_support::SegmentFailure> {
        if *input_p5 {
            return ::core::result::Result::Ok(());
        }
        let local_1: ::std::string::String = ::std::string::String::from(
            (input_p6).as_str(),
        );
        if !(argument_0) {
            {
                let next = ::std::string::String::from("pressed");
                pending_0.write(next);
            }
        }
        signals
            .push(
                VerdantGraphPointSignal::selected(VerdantGraphPointData0 {
                    authority: ::std::string::String::from((local_1).as_str()),
                }),
            );
        if argument_0 {
            let local_2: ::core::primitive::f64 = *input_p1;
            let local_3: ::core::primitive::f64 = *input_p2;
            {
                let next = ::std::string::String::from("idle");
                pending_0.write(next);
            }
            {
                let next = local_2;
                pending_1.write(next);
            }
            {
                let next = local_3;
                pending_2.write(next);
            }
            signals
                .push(
                    VerdantGraphPointSignal::valueCommit(VerdantGraphPointData2 {
                        x: local_2,
                        y: local_3,
                        reset: true,
                        authority: ::std::string::String::from((local_1).as_str()),
                    }),
                );
            ::core::result::Result::Ok(())
        } else {
            ::core::result::Result::Ok(())
        }
    }
    pub fn new(props: VerdantGraphPointProps) -> Self {
        let field_0 = ::std::string::String::from("idle");
        let field_1 = *&props.x;
        let field_2 = *&props.y;
        let field_3 = Self::__pui_f17_b0(&props.hasY);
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
            &VerdantGraphPointProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantGraphPointProjection {
        VerdantGraphPointProjection {
            label: ::std::string::String::from((&self.props.label).as_str()),
            x: *&self.props.x,
            y: *&self.props.y,
            hasX: *&self.props.hasX,
            hasY: *&self.props.hasY,
            disabled: *&self.props.disabled,
            authority: ::std::string::String::from((&self.props.authority).as_str()),
            phase: ::std::string::String::from((&self.field_0).as_str()),
            previewX: *&self.field_1,
            previewY: *&self.field_2,
            axis: ::std::string::String::from((&self.field_3).as_str()),
            focused: *&self.field_4,
            active: !(((&self.field_0).as_str()) == ("idle")),
            activeValue: Self::__pui_f19_b0(&self.field_3, &self.field_1, &self.field_2),
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantGraphPointProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantGraphPointCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantGraphPointProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.label) != (props.label)
            || ((self.props.x).to_bits() != (props.x).to_bits())
                && !((self.props.x).is_nan() && (props.x).is_nan())
            || ((self.props.y).to_bits() != (props.y).to_bits())
                && !((self.props.y).is_nan() && (props.y).is_nan())
            || (self.props.hasX) != (props.hasX) || (self.props.hasY) != (props.hasY)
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
    ) -> VerdantGraphPointActions<'a, 'app> {
        VerdantGraphPointActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantGraphPointCommand,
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
        command: VerdantGraphPointCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantGraphPointCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantGraphPointCommand::Action20(argument_0) => {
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
                if let ::core::result::Result::Err(failure) = Self::__pui_f20_b0(
                    argument_0,
                    &self.props.disabled,
                    &self.props.authority,
                    &self.props.x,
                    &self.props.y,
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
                    changed |= (self.field_3) != (next);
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
            VerdantGraphPointCommand::Action21(argument_0, argument_1, argument_2) => {
                let mut changed = false;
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
                let local_4: ::std::string::String = ::std::string::String::from(
                    (&self.field_0).as_str(),
                );
                if ((local_4).as_str()) == ("idle") {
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
                if ((local_4).as_str()) == ("pressed") {
                    local_3 = !(argument_2);
                } else {
                    local_3 = false;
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
                    let next = argument_1;
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                {
                    let signal = VerdantGraphPointSignal::valuePreview(VerdantGraphPointData1 {
                        x: argument_0,
                        y: argument_1,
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
            }
            VerdantGraphPointCommand::Action22(argument_0, argument_1, argument_2) => {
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
                {
                    let next = ::std::string::String::from("idle");
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    let next = *&self.props.x;
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                {
                    let next = *&self.props.y;
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                {
                    let signal = VerdantGraphPointSignal::valueCommit(VerdantGraphPointData2 {
                        x: argument_0,
                        y: argument_1,
                        reset: argument_2,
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
            }
            VerdantGraphPointCommand::Action23(argument_0) => {
                let mut changed = false;
                let local_1: ::core::primitive::bool = !(((&self.field_0).as_str())
                    == ("idle"));
                {
                    let next = ::std::string::String::from("idle");
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    let next = *&self.props.x;
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                {
                    let next = *&self.props.y;
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                if local_1 {
                    let local_2: ::std::string::String = ::std::string::String::from(
                        (&self.props.authority).as_str(),
                    );
                    {
                        let signal = VerdantGraphPointSignal::interactionCancel(VerdantGraphPointData3 {
                            authority: ::std::string::String::from((local_2).as_str()),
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
            VerdantGraphPointCommand::Action24() => {
                let mut changed = false;
                let local_0: ::core::primitive::bool;
                let local_1: ::core::primitive::bool;
                let local_2: ::std::string::String;
                if *&self.props.disabled {
                    local_0 = true;
                } else {
                    local_0 = !(*&self.props.hasX);
                }
                if local_0 {
                    local_1 = true;
                } else {
                    local_1 = !(*&self.props.hasY);
                }
                if local_1 {
                    return {
                        if changed {
                            cx.notify();
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                if ((&self.field_3).as_str()) == ("x") {
                    local_2 = ::std::string::String::from("y");
                } else {
                    local_2 = ::std::string::String::from("x");
                }
                {
                    let next = ::std::string::String::from((local_2).as_str());
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantGraphPointCommand::Action25(argument_0) => {
                let mut changed = false;
                let local_1: ::core::primitive::bool;
                let local_2: ::core::primitive::bool;
                if *&self.props.disabled {
                    return {
                        if changed {
                            cx.notify();
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                if ((argument_0).as_str()) == ("x") {
                    local_1 = !(*&self.props.hasX);
                } else {
                    local_1 = false;
                }
                if local_1 {
                    return {
                        if changed {
                            cx.notify();
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                if ((argument_0).as_str()) == ("y") {
                    local_2 = !(*&self.props.hasY);
                } else {
                    local_2 = false;
                }
                if local_2 {
                    return {
                        if changed {
                            cx.notify();
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                {
                    let next = ::std::string::String::from((argument_0).as_str());
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantGraphPointCommand::Action26(argument_0, argument_1) => {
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
                        let next = argument_1;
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
            VerdantGraphPointCommand::Action27() => {
                if *&self.props.disabled {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                {
                    let signal = VerdantGraphPointSignal::contextMenu(VerdantGraphPointData0 {
                        authority: ::std::string::String::from(
                            (&self.props.authority).as_str(),
                        ),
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
            VerdantGraphPointCommand::Action28() => {
                if *&self.props.disabled {
                    return ::proto_ui_gpui_support::ActionOutcome::Committed;
                }
                let local_0: ::std::string::String = ::std::string::String::from(
                    (&self.field_3).as_str(),
                );
                {
                    let signal = VerdantGraphPointSignal::exactEntry(VerdantGraphPointData4 {
                        axis: ::std::string::String::from((local_0).as_str()),
                        authority: ::std::string::String::from(
                            (&self.props.authority).as_str(),
                        ),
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
            VerdantGraphPointCommand::Action29(argument_0) => {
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
impl ::gpui::Render for VerdantGraphPoint {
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
        //Proto "text region" at "proto-ui-04/src/graph-point.proto.ts":6006-6031.
        let text_1 = ::gpui::SharedString::from(
            ::std::string::String::from((&self.props.label).as_str()),
        );
        {
            //Proto "div" at "proto-ui-04/src/graph-point.proto.ts":5982-6033.
            let mut node = ::gpui::div();
            if let ::core::option::Option::Some(appearance) = &self.appearance {
                appearance(&self.projection(), node.style());
            }
            node = node
                .child(
                    ::gpui::Text::new(
                        ("VerdantGraphPoint/1", cx.entity_id()).into(),
                        text_1,
                    ),
                );
            node
        }
    }
}
