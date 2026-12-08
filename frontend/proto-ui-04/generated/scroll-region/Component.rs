///Proto "record" at "proto-ui-04/src/scroll-region.proto.ts":1978-2014.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantScrollRegionData0 {
    ///Proto "offsetX" at "proto-ui-04/src/scroll-region.proto.ts":1980-1996.
    pub offsetX: ::core::primitive::f64,
    ///Proto "offsetY" at "proto-ui-04/src/scroll-region.proto.ts":1997-2012.
    pub offsetY: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantScrollRegionData0,
    right: &VerdantScrollRegionData0,
) -> ::core::primitive::bool {
    ((left.offsetX).to_bits() != (right.offsetX).to_bits())
        && !((left.offsetX).is_nan() && (right.offsetX).is_nan())
        || ((left.offsetY).to_bits() != (right.offsetY).to_bits())
            && !((left.offsetY).is_nan() && (right.offsetY).is_nan())
}
///Proto "record" at "proto-ui-04/src/scroll-region.proto.ts":2074-2110.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantScrollRegionData1 {
    ///Proto "authority" at "proto-ui-04/src/scroll-region.proto.ts":2091-2108.
    pub authority: ::std::string::String,
    ///Proto "index" at "proto-ui-04/src/scroll-region.proto.ts":2076-2090.
    pub index: ::core::primitive::f64,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_1(
    left: &VerdantScrollRegionData1,
    right: &VerdantScrollRegionData1,
) -> ::core::primitive::bool {
    (left.authority) != (right.authority)
        || ((left.index).to_bits() != (right.index).to_bits())
            && !((left.index).is_nan() && (right.index).is_nan())
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantScrollRegionProps {
    ///Proto "label" at "proto-ui-04/src/scroll-region.proto.ts":185-223.
    pub label: ::std::string::String,
    ///Proto "axis" at "proto-ui-04/src/scroll-region.proto.ts":231-276.
    pub axis: ::std::string::String,
    ///Proto "tabStop" at "proto-ui-04/src/scroll-region.proto.ts":284-327.
    pub tabStop: ::core::primitive::bool,
}
#[allow(non_snake_case)]
impl VerdantScrollRegionProps {
    pub fn new() -> Self {
        Self {
            label: ::std::string::String::from(""),
            axis: ::std::string::String::from("vertical"),
            tabStop: true,
        }
    }
}
impl ::core::default::Default for VerdantScrollRegionProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantScrollRegionProjection {
    label: ::std::string::String,
    axis: ::std::string::String,
    tabStop: ::core::primitive::bool,
    offsetX: ::core::primitive::f64,
    offsetY: ::core::primitive::f64,
    viewportRatio: ::core::primitive::f64,
    atStart: ::core::primitive::bool,
    atEnd: ::core::primitive::bool,
    hasReveal: ::core::primitive::bool,
    revealIndex: ::core::primitive::f64,
    revealAuthority: ::std::string::String,
    focused: ::core::primitive::bool,
    allowX: ::core::primitive::bool,
    allowY: ::core::primitive::bool,
}
#[allow(non_snake_case)]
impl VerdantScrollRegionProjection {
    ///Proto "label" at "proto-ui-04/src/scroll-region.proto.ts":1315-1353.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "axis" at "proto-ui-04/src/scroll-region.proto.ts":1359-1395.
    pub fn axis(&self) -> &::core::primitive::str {
        self.axis.as_str()
    }
    ///Proto "tabStop" at "proto-ui-04/src/scroll-region.proto.ts":1401-1443.
    pub fn tabStop(&self) -> ::core::primitive::bool {
        self.tabStop
    }
    ///Proto "offsetX" at "proto-ui-04/src/scroll-region.proto.ts":1449-1485.
    pub fn offsetX(&self) -> ::core::primitive::f64 {
        self.offsetX
    }
    ///Proto "offsetY" at "proto-ui-04/src/scroll-region.proto.ts":1491-1527.
    pub fn offsetY(&self) -> ::core::primitive::f64 {
        self.offsetY
    }
    ///Proto "viewportRatio" at "proto-ui-04/src/scroll-region.proto.ts":1533-1581.
    pub fn viewportRatio(&self) -> ::core::primitive::f64 {
        self.viewportRatio
    }
    ///Proto "atStart" at "proto-ui-04/src/scroll-region.proto.ts":1587-1623.
    pub fn atStart(&self) -> ::core::primitive::bool {
        self.atStart
    }
    ///Proto "atEnd" at "proto-ui-04/src/scroll-region.proto.ts":1629-1661.
    pub fn atEnd(&self) -> ::core::primitive::bool {
        self.atEnd
    }
    ///Proto "hasReveal" at "proto-ui-04/src/scroll-region.proto.ts":1667-1707.
    pub fn hasReveal(&self) -> ::core::primitive::bool {
        self.hasReveal
    }
    ///Proto "revealIndex" at "proto-ui-04/src/scroll-region.proto.ts":1713-1757.
    pub fn revealIndex(&self) -> ::core::primitive::f64 {
        self.revealIndex
    }
    ///Proto "revealAuthority" at "proto-ui-04/src/scroll-region.proto.ts":1763-1815.
    pub fn revealAuthority(&self) -> &::core::primitive::str {
        self.revealAuthority.as_str()
    }
    ///Proto "focused" at "proto-ui-04/src/scroll-region.proto.ts":1821-1857.
    pub fn focused(&self) -> ::core::primitive::bool {
        self.focused
    }
    ///Proto "allowX" at "proto-ui-04/src/scroll-region.proto.ts":1863-1897.
    pub fn allowX(&self) -> ::core::primitive::bool {
        self.allowX
    }
    ///Proto "allowY" at "proto-ui-04/src/scroll-region.proto.ts":1903-1937.
    pub fn allowY(&self) -> ::core::primitive::bool {
        self.allowY
    }
}
///Proto "VerdantScrollRegion" at "proto-ui-04/src/scroll-region.proto.ts":76-3777. Authored prototype "verdant-scroll-region".
#[allow(non_camel_case_types)]
pub struct VerdantScrollRegion {
    props: VerdantScrollRegionProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantScrollRegionProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    field_0: ::core::primitive::f64,
    field_1: ::core::primitive::f64,
    field_2: ::core::primitive::f64,
    field_3: ::core::primitive::bool,
    field_4: ::core::primitive::bool,
    field_5: ::core::primitive::bool,
    field_6: ::core::primitive::f64,
    field_7: ::std::string::String,
    field_8: ::core::primitive::bool,
    publication: ::proto_ui_gpui_support::PublicationQueue<VerdantScrollRegionCommand>,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantScrollRegionSignal {
    ///Proto "scrolled" at "proto-ui-04/src/scroll-region.proto.ts":1961-2027.
    scrolled(VerdantScrollRegionData0),
    ///Proto "revealRequested" at "proto-ui-04/src/scroll-region.proto.ts":2057-2142.
    revealRequested(VerdantScrollRegionData1),
}
impl ::gpui::EventEmitter<VerdantScrollRegionSignal> for VerdantScrollRegion {}
#[allow(non_camel_case_types)]
pub struct VerdantScrollRegionActions<'a, 'app> {
    owner: &'a mut VerdantScrollRegion,
    cx: &'a mut ::gpui::Context<'app, VerdantScrollRegion>,
}
#[allow(non_snake_case)]
impl VerdantScrollRegionActions<'_, '_> {
    ///Proto "syncMetrics" at "proto-ui-04/src/scroll-region.proto.ts":2169-2458.
    pub fn syncMetrics(
        &mut self,
        x: ::core::primitive::f64,
        y: ::core::primitive::f64,
        ratio: ::core::primitive::f64,
        start: ::core::primitive::bool,
        end: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (x, y, ratio, start, end),
            |view, cx, (argument_0, argument_1, argument_2, argument_3, argument_4)| {
                view
                    .__pui_submit(
                        VerdantScrollRegionCommand::Action23(
                            argument_0,
                            argument_1,
                            argument_2,
                            argument_3,
                            argument_4,
                        ),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "applyOffset" at "proto-ui-04/src/scroll-region.proto.ts":2485-2658.
    pub fn applyOffset(
        &mut self,
        x: ::core::primitive::f64,
        y: ::core::primitive::f64,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (x, y),
            |view, cx, (argument_0, argument_1)| {
                view
                    .__pui_submit(
                        VerdantScrollRegionCommand::Action24(argument_0, argument_1),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "requestReveal" at "proto-ui-04/src/scroll-region.proto.ts":2687-3095.
    pub fn requestReveal(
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
                        VerdantScrollRegionCommand::Action25(argument_0, argument_1),
                        cx,
                    )
            },
            |_, _| {},
        )
    }
    ///Proto "clearReveal" at "proto-ui-04/src/scroll-region.proto.ts":3122-3304.
    pub fn clearReveal(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| view.__pui_submit(VerdantScrollRegionCommand::Action26(), cx),
            |_, _| {},
        )
    }
    ///Proto "setFocused" at "proto-ui-04/src/scroll-region.proto.ts":3330-3431.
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
                view.__pui_submit(VerdantScrollRegionCommand::Action27(argument_0), cx)
            },
            |_, _| {},
        )
    }
}
#[allow(non_camel_case_types)]
enum VerdantScrollRegionCommand {
    Props(VerdantScrollRegionProps),
    Action23(
        ::core::primitive::f64,
        ::core::primitive::f64,
        ::core::primitive::f64,
        ::core::primitive::bool,
        ::core::primitive::bool,
    ),
    Action24(::core::primitive::f64, ::core::primitive::f64),
    Action25(::core::primitive::f64, ::std::string::String),
    Action26(),
    Action27(::core::primitive::bool),
}
#[allow(non_snake_case)]
impl VerdantScrollRegion {
    pub fn new(props: VerdantScrollRegionProps) -> Self {
        let field_0 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        let field_1 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        let field_2 = ::core::primitive::f64::from_bits(0x3ff0000000000000_u64);
        let field_3 = true;
        let field_4 = true;
        let field_5 = false;
        let field_6 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        let field_7 = ::std::string::String::from("");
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
            &VerdantScrollRegionProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantScrollRegionProjection {
        VerdantScrollRegionProjection {
            label: ::std::string::String::from((&self.props.label).as_str()),
            axis: ::std::string::String::from((&self.props.axis).as_str()),
            tabStop: *&self.props.tabStop,
            offsetX: *&self.field_0,
            offsetY: *&self.field_1,
            viewportRatio: *&self.field_2,
            atStart: *&self.field_3,
            atEnd: *&self.field_4,
            hasReveal: *&self.field_5,
            revealIndex: *&self.field_6,
            revealAuthority: ::std::string::String::from((&self.field_7).as_str()),
            focused: *&self.field_8,
            allowX: !(((&self.props.axis).as_str()) == ("vertical")),
            allowY: !(((&self.props.axis).as_str()) == ("horizontal")),
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantScrollRegionProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantScrollRegionCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantScrollRegionProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.label) != (props.label)
            || (self.props.axis) != (props.axis)
            || (self.props.tabStop) != (props.tabStop);
        self.props = props;
        if changed {
            cx.notify();
            self.publication.after_effects(cx, Self::__pui_resume);
        }
    }
    pub fn actions<'a, 'app>(
        &'a mut self,
        cx: &'a mut ::gpui::Context<'app, Self>,
    ) -> VerdantScrollRegionActions<'a, 'app> {
        VerdantScrollRegionActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantScrollRegionCommand,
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
        command: VerdantScrollRegionCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantScrollRegionCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantScrollRegionCommand::Action23(
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                argument_4,
            ) => {
                let mut changed = false;
                {
                    let next = argument_0;
                    changed
                        |= ((self.field_0).to_bits() != (next).to_bits())
                            && !((self.field_0).is_nan() && (next).is_nan());
                    self.field_0 = next;
                }
                {
                    let next = argument_1;
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                {
                    let next = argument_2;
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                {
                    let next = argument_3;
                    changed |= (self.field_3) != (next);
                    self.field_3 = next;
                }
                {
                    let next = argument_4;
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
            VerdantScrollRegionCommand::Action24(argument_0, argument_1) => {
                let mut changed = false;
                {
                    let next = argument_0;
                    changed
                        |= ((self.field_0).to_bits() != (next).to_bits())
                            && !((self.field_0).is_nan() && (next).is_nan());
                    self.field_0 = next;
                }
                {
                    let next = argument_1;
                    changed
                        |= ((self.field_1).to_bits() != (next).to_bits())
                            && !((self.field_1).is_nan() && (next).is_nan());
                    self.field_1 = next;
                }
                {
                    let signal = VerdantScrollRegionSignal::scrolled(VerdantScrollRegionData0 {
                        offsetX: argument_0,
                        offsetY: argument_1,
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
            VerdantScrollRegionCommand::Action25(argument_0, argument_1) => {
                let mut changed = false;
                let local_2: ::core::primitive::bool;
                let local_3: ::core::primitive::bool;
                if *&self.field_5 {
                    local_2 = (*&self.field_6) == (argument_0);
                } else {
                    local_2 = false;
                }
                if local_2 {
                    local_3 = ((&self.field_7).as_str()) == ((argument_1).as_str());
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
                    let next = true;
                    changed |= (self.field_5) != (next);
                    self.field_5 = next;
                }
                {
                    let next = argument_0;
                    changed
                        |= ((self.field_6).to_bits() != (next).to_bits())
                            && !((self.field_6).is_nan() && (next).is_nan());
                    self.field_6 = next;
                }
                {
                    let next = ::std::string::String::from((argument_1).as_str());
                    changed |= (self.field_7) != (next);
                    self.field_7 = next;
                }
                {
                    let signal = VerdantScrollRegionSignal::revealRequested(VerdantScrollRegionData1 {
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
            VerdantScrollRegionCommand::Action26() => {
                let mut changed = false;
                if !(*&self.field_5) {
                    return {
                        if changed {
                            cx.notify();
                        }
                        ::proto_ui_gpui_support::ActionOutcome::Committed
                    };
                }
                {
                    let next = false;
                    changed |= (self.field_5) != (next);
                    self.field_5 = next;
                }
                {
                    let next = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
                    changed
                        |= ((self.field_6).to_bits() != (next).to_bits())
                            && !((self.field_6).is_nan() && (next).is_nan());
                    self.field_6 = next;
                }
                {
                    let next = ::std::string::String::from("");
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
            VerdantScrollRegionCommand::Action27(argument_0) => {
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
impl ::gpui::Render for VerdantScrollRegion {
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
        //Proto "text region" at "proto-ui-04/src/scroll-region.proto.ts":3741-3766.
        let text_1 = ::gpui::SharedString::from(
            ::std::string::String::from((&self.props.label).as_str()),
        );
        {
            //Proto "div" at "proto-ui-04/src/scroll-region.proto.ts":3717-3768.
            let mut node = ::gpui::div();
            if let ::core::option::Option::Some(appearance) = &self.appearance {
                appearance(&self.projection(), node.style());
            }
            node = node
                .child(
                    ::gpui::Text::new(
                        ("VerdantScrollRegion/1", cx.entity_id()).into(),
                        text_1,
                    ),
                );
            node
        }
    }
}
