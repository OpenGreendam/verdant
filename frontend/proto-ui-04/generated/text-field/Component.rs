///Proto "record" at "proto-ui-04/src/text-field.proto.ts":2292-2329.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantTextFieldData0 {
    ///Proto "composing" at "proto-ui-04/src/text-field.proto.ts":2309-2327.
    pub composing: ::core::primitive::bool,
    ///Proto "value" at "proto-ui-04/src/text-field.proto.ts":2294-2308.
    pub value: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantTextFieldData0,
    right: &VerdantTextFieldData0,
) -> ::core::primitive::bool {
    (left.composing) != (right.composing) || (left.value) != (right.value)
}
///Proto "record" at "proto-ui-04/src/text-field.proto.ts":2389-2406.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantTextFieldData1 {
    ///Proto "value" at "proto-ui-04/src/text-field.proto.ts":2391-2404.
    pub value: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_1(
    left: &VerdantTextFieldData1,
    right: &VerdantTextFieldData1,
) -> ::core::primitive::bool {
    (left.value) != (right.value)
}
///Proto "record" at "proto-ui-04/src/text-field.proto.ts":2609-2644.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantTextFieldData2 {
    ///Proto "forward" at "proto-ui-04/src/text-field.proto.ts":2626-2642.
    pub forward: ::core::primitive::bool,
    ///Proto "value" at "proto-ui-04/src/text-field.proto.ts":2611-2625.
    pub value: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_2(
    left: &VerdantTextFieldData2,
    right: &VerdantTextFieldData2,
) -> ::core::primitive::bool {
    (left.forward) != (right.forward) || (left.value) != (right.value)
}
///Proto "record" at "proto-ui-04/src/text-field.proto.ts":2766-2859.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantTextFieldData3 {
    ///Proto "command" at "proto-ui-04/src/text-field.proto.ts":2836-2853.
    pub command: ::core::primitive::bool,
    ///Proto "key" at "proto-ui-04/src/text-field.proto.ts":2774-2786.
    pub key: ::std::string::String,
    ///Proto "shift" at "proto-ui-04/src/text-field.proto.ts":2814-2829.
    pub shift: ::core::primitive::bool,
    ///Proto "value" at "proto-ui-04/src/text-field.proto.ts":2793-2807.
    pub value: ::std::string::String,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_3(
    left: &VerdantTextFieldData3,
    right: &VerdantTextFieldData3,
) -> ::core::primitive::bool {
    (left.command) != (right.command) || (left.key) != (right.key)
        || (left.shift) != (right.shift) || (left.value) != (right.value)
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantTextFieldProps {
    ///Proto "label" at "proto-ui-04/src/text-field.proto.ts":182-220.
    pub label: ::std::string::String,
    ///Proto "initialValue" at "proto-ui-04/src/text-field.proto.ts":228-273.
    pub initialValue: ::std::string::String,
    ///Proto "readOnly" at "proto-ui-04/src/text-field.proto.ts":281-326.
    pub readOnly: ::core::primitive::bool,
    ///Proto "disabled" at "proto-ui-04/src/text-field.proto.ts":334-379.
    pub disabled: ::core::primitive::bool,
    ///Proto "submitOnEnter" at "proto-ui-04/src/text-field.proto.ts":387-437.
    pub submitOnEnter: ::core::primitive::bool,
    ///Proto "cancelOnEscape" at "proto-ui-04/src/text-field.proto.ts":445-496.
    pub cancelOnEscape: ::core::primitive::bool,
    ///Proto "advanceOnTab" at "proto-ui-04/src/text-field.proto.ts":504-553.
    pub advanceOnTab: ::core::primitive::bool,
    ///Proto "commitOnBlur" at "proto-ui-04/src/text-field.proto.ts":561-610.
    pub commitOnBlur: ::core::primitive::bool,
    ///Proto "searchNavigation" at "proto-ui-04/src/text-field.proto.ts":618-671.
    pub searchNavigation: ::core::primitive::bool,
    ///Proto "hasNumeric" at "proto-ui-04/src/text-field.proto.ts":679-726.
    pub hasNumeric: ::core::primitive::bool,
}
#[allow(non_snake_case)]
impl VerdantTextFieldProps {
    pub fn new() -> Self {
        Self {
            label: ::std::string::String::from(""),
            initialValue: ::std::string::String::from(""),
            readOnly: false,
            disabled: false,
            submitOnEnter: false,
            cancelOnEscape: false,
            advanceOnTab: false,
            commitOnBlur: false,
            searchNavigation: false,
            hasNumeric: false,
        }
    }
}
impl ::core::default::Default for VerdantTextFieldProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantTextFieldProjection {
    label: ::std::string::String,
    readOnly: ::core::primitive::bool,
    disabled: ::core::primitive::bool,
    value: ::std::string::String,
    composing: ::core::primitive::bool,
    selStartUtf16: ::core::primitive::f64,
    selEndUtf16: ::core::primitive::f64,
    selectionReversed: ::core::primitive::bool,
    focused: ::core::primitive::bool,
    typingCoalescing: ::core::primitive::bool,
    isEmpty: ::core::primitive::bool,
    hasSelection: ::core::primitive::bool,
}
#[allow(non_snake_case)]
impl VerdantTextFieldProjection {
    ///Proto "label" at "proto-ui-04/src/text-field.proto.ts":1668-1706.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "readOnly" at "proto-ui-04/src/text-field.proto.ts":1712-1756.
    pub fn readOnly(&self) -> ::core::primitive::bool {
        self.readOnly
    }
    ///Proto "disabled" at "proto-ui-04/src/text-field.proto.ts":1762-1806.
    pub fn disabled(&self) -> ::core::primitive::bool {
        self.disabled
    }
    ///Proto "value" at "proto-ui-04/src/text-field.proto.ts":1812-1844.
    pub fn value(&self) -> &::core::primitive::str {
        self.value.as_str()
    }
    ///Proto "composing" at "proto-ui-04/src/text-field.proto.ts":1850-1890.
    pub fn composing(&self) -> ::core::primitive::bool {
        self.composing
    }
    ///Proto "selStartUtf16" at "proto-ui-04/src/text-field.proto.ts":1896-1944.
    pub fn selStartUtf16(&self) -> ::core::primitive::f64 {
        self.selStartUtf16
    }
    ///Proto "selEndUtf16" at "proto-ui-04/src/text-field.proto.ts":1950-1994.
    pub fn selEndUtf16(&self) -> ::core::primitive::f64 {
        self.selEndUtf16
    }
    ///Proto "selectionReversed" at "proto-ui-04/src/text-field.proto.ts":2000-2056.
    pub fn selectionReversed(&self) -> ::core::primitive::bool {
        self.selectionReversed
    }
    ///Proto "focused" at "proto-ui-04/src/text-field.proto.ts":2062-2098.
    pub fn focused(&self) -> ::core::primitive::bool {
        self.focused
    }
    ///Proto "typingCoalescing" at "proto-ui-04/src/text-field.proto.ts":2104-2158.
    pub fn typingCoalescing(&self) -> ::core::primitive::bool {
        self.typingCoalescing
    }
    ///Proto "isEmpty" at "proto-ui-04/src/text-field.proto.ts":2164-2200.
    pub fn isEmpty(&self) -> ::core::primitive::bool {
        self.isEmpty
    }
    ///Proto "hasSelection" at "proto-ui-04/src/text-field.proto.ts":2206-2252.
    pub fn hasSelection(&self) -> ::core::primitive::bool {
        self.hasSelection
    }
}
///Proto "VerdantTextField" at "proto-ui-04/src/text-field.proto.ts":76-6047. Authored prototype "verdant-text-field".
#[allow(non_camel_case_types)]
pub struct VerdantTextField {
    props: VerdantTextFieldProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantTextFieldProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    field_0: ::std::string::String,
    field_1: ::core::primitive::bool,
    field_2: ::core::primitive::f64,
    field_3: ::core::primitive::f64,
    field_4: ::core::primitive::bool,
    field_5: ::core::primitive::bool,
    field_6: ::core::primitive::bool,
    publication: ::proto_ui_gpui_support::PublicationQueue<VerdantTextFieldCommand>,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantTextFieldSignal {
    ///Proto "changed" at "proto-ui-04/src/text-field.proto.ts":2275-2341.
    changed(VerdantTextFieldData0),
    ///Proto "compositionEnded" at "proto-ui-04/src/text-field.proto.ts":2372-2427.
    compositionEnded(VerdantTextFieldData1),
    ///Proto "submitted" at "proto-ui-04/src/text-field.proto.ts":2451-2499.
    submitted(VerdantTextFieldData1),
    ///Proto "canceled" at "proto-ui-04/src/text-field.proto.ts":2522-2569.
    canceled(VerdantTextFieldData1),
    ///Proto "advanced" at "proto-ui-04/src/text-field.proto.ts":2592-2657.
    advanced(VerdantTextFieldData2),
    ///Proto "blurred" at "proto-ui-04/src/text-field.proto.ts":2679-2725.
    blurred(VerdantTextFieldData1),
    ///Proto "navigated" at "proto-ui-04/src/text-field.proto.ts":2749-2873.
    navigated(VerdantTextFieldData3),
}
impl ::gpui::EventEmitter<VerdantTextFieldSignal> for VerdantTextField {}
impl ::gpui::EventEmitter<::proto_ui_gpui_support::SegmentFailure> for VerdantTextField {}
#[allow(non_camel_case_types)]
pub struct VerdantTextFieldActions<'a, 'app> {
    owner: &'a mut VerdantTextField,
    cx: &'a mut ::gpui::Context<'app, VerdantTextField>,
}
#[allow(non_snake_case)]
impl VerdantTextFieldActions<'_, '_> {
    ///Proto "syncValue" at "proto-ui-04/src/text-field.proto.ts":2898-3357.
    pub fn syncValue(
        &mut self,
        nextValue: ::std::string::String,
        selStart: ::core::primitive::f64,
        selEnd: ::core::primitive::f64,
        isComposing: ::core::primitive::bool,
        coalescing: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextValue, selStart, selEnd, isComposing, coalescing),
            |view, cx, (argument_0, argument_1, argument_2, argument_3, argument_4)| {
                view
                    .__pui_submit(
                        VerdantTextFieldCommand::Action20(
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
    ///Proto "editText" at "proto-ui-04/src/text-field.proto.ts":3381-4121.
    pub fn editText(
        &mut self,
        nextValue: ::std::string::String,
        selStart: ::core::primitive::f64,
        selEnd: ::core::primitive::f64,
        isComposing: ::core::primitive::bool,
        endedComposition: ::core::primitive::bool,
        coalescing: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (nextValue, selStart, selEnd, isComposing, endedComposition, coalescing),
            |
                view,
                cx,
                (argument_0, argument_1, argument_2, argument_3, argument_4, argument_5)|
            {
                view
                    .__pui_submit(
                        VerdantTextFieldCommand::Action21(
                            argument_0,
                            argument_1,
                            argument_2,
                            argument_3,
                            argument_4,
                            argument_5,
                        ),
                        cx,
                    )
            },
            |failure, cx| cx.emit(failure),
        )
    }
    ///Proto "endComposition" at "proto-ui-04/src/text-field.proto.ts":4151-4330.
    pub fn endComposition(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| view.__pui_submit(VerdantTextFieldCommand::Action22(), cx),
            |_, _| {},
        )
    }
    ///Proto "setSelection" at "proto-ui-04/src/text-field.proto.ts":4358-4601.
    pub fn setSelection(
        &mut self,
        selStart: ::core::primitive::f64,
        selEnd: ::core::primitive::f64,
        reversed: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (selStart, selEnd, reversed),
            |view, cx, (argument_0, argument_1, argument_2)| {
                view
                    .__pui_submit(
                        VerdantTextFieldCommand::Action23(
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
    ///Proto "setFocused" at "proto-ui-04/src/text-field.proto.ts":4627-4728.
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
                view.__pui_submit(VerdantTextFieldCommand::Action24(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "submit" at "proto-ui-04/src/text-field.proto.ts":4750-4842.
    pub fn submit(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| view.__pui_submit(VerdantTextFieldCommand::Action25(), cx),
            |_, _| {},
        )
    }
    ///Proto "cancel" at "proto-ui-04/src/text-field.proto.ts":4864-4955.
    pub fn cancel(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| view.__pui_submit(VerdantTextFieldCommand::Action26(), cx),
            |_, _| {},
        )
    }
    ///Proto "advance" at "proto-ui-04/src/text-field.proto.ts":4978-5097.
    pub fn advance(
        &mut self,
        forward: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (forward,),
            |view, cx, (argument_0,)| {
                view.__pui_submit(VerdantTextFieldCommand::Action27(argument_0), cx)
            },
            |_, _| {},
        )
    }
    ///Proto "blur" at "proto-ui-04/src/text-field.proto.ts":5117-5320.
    pub fn blur(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (),
            |view, cx, ()| view.__pui_submit(VerdantTextFieldCommand::Action28(), cx),
            |_, _| {},
        )
    }
    ///Proto "navigate" at "proto-ui-04/src/text-field.proto.ts":5344-5506.
    pub fn navigate(
        &mut self,
        key: ::std::string::String,
        shift: ::core::primitive::bool,
        command: ::core::primitive::bool,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        ::proto_ui_gpui_support::dispatch_action(
            !self.owner.publication.is_publishing(),
            self.owner,
            self.cx,
            (key, shift, command),
            |view, cx, (argument_0, argument_1, argument_2)| {
                view
                    .__pui_submit(
                        VerdantTextFieldCommand::Action29(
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
}
#[allow(non_camel_case_types)]
enum VerdantTextFieldCommand {
    Props(VerdantTextFieldProps),
    Action20(
        ::std::string::String,
        ::core::primitive::f64,
        ::core::primitive::f64,
        ::core::primitive::bool,
        ::core::primitive::bool,
    ),
    Action21(
        ::std::string::String,
        ::core::primitive::f64,
        ::core::primitive::f64,
        ::core::primitive::bool,
        ::core::primitive::bool,
        ::core::primitive::bool,
    ),
    Action22(),
    Action23(::core::primitive::f64, ::core::primitive::f64, ::core::primitive::bool),
    Action24(::core::primitive::bool),
    Action25(),
    Action26(),
    Action27(::core::primitive::bool),
    Action28(),
    Action29(::std::string::String, ::core::primitive::bool, ::core::primitive::bool),
}
#[allow(non_snake_case)]
impl VerdantTextField {
    ///Proto "hasSelection" at "proto-ui-04/src/text-field.proto.ts":1556-1661.
    #[allow(unused_variables)]
    fn __pui_f19_b0(
        input_f2: &::core::primitive::f64,
        input_f3: &::core::primitive::f64,
    ) -> ::core::primitive::bool {
        let local_0: ::core::primitive::f64 = *input_f2;
        !((local_0) == (*input_f3))
    }
    ///Proto "editText" at "proto-ui-04/src/text-field.proto.ts":3381-4121.
    #[allow(unused_variables)]
    fn __pui_f21_b0(
        argument_0: &::core::primitive::str,
        argument_1: ::core::primitive::f64,
        argument_2: ::core::primitive::f64,
        argument_3: ::core::primitive::bool,
        argument_4: ::core::primitive::bool,
        argument_5: ::core::primitive::bool,
        input_p3: &::core::primitive::bool,
        input_p2: &::core::primitive::bool,
        pending_0: &mut ::proto_ui_gpui_support::PendingWrite<'_, ::std::string::String>,
        pending_1: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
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
        pending_5: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        pending_6: &mut ::proto_ui_gpui_support::PendingWrite<
            '_,
            ::core::primitive::bool,
        >,
        signals: &mut ::std::vec::Vec<VerdantTextFieldSignal>,
    ) -> ::core::result::Result<(), ::proto_ui_gpui_support::SegmentFailure> {
        let local_6: ::core::primitive::bool;
        if *input_p3 {
            local_6 = true;
        } else {
            local_6 = *input_p2;
        }
        if local_6 {
            return ::core::result::Result::Ok(());
        }
        {
            let next = ::std::string::String::from(argument_0);
            pending_0.write(next);
        }
        {
            let next = argument_1;
            pending_2.write(next);
        }
        {
            let next = argument_2;
            pending_3.write(next);
        }
        {
            let next = false;
            pending_4.write(next);
        }
        {
            let next = argument_3;
            pending_1.write(next);
        }
        {
            let next = argument_5;
            pending_6.write(next);
        }
        if argument_4 {
            signals
                .push(
                    VerdantTextFieldSignal::compositionEnded(VerdantTextFieldData1 {
                        value: ::std::string::String::from(argument_0),
                    }),
                );
        }
        signals
            .push(
                VerdantTextFieldSignal::changed(VerdantTextFieldData0 {
                    value: ::std::string::String::from(argument_0),
                    composing: argument_3,
                }),
            );
        ::core::result::Result::Ok(())
    }
    pub fn new(props: VerdantTextFieldProps) -> Self {
        let field_0 = ::std::string::String::from((&props.initialValue).as_str());
        let field_1 = false;
        let field_2 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        let field_3 = ::core::primitive::f64::from_bits(0x0000000000000000_u64);
        let field_4 = false;
        let field_5 = false;
        let field_6 = false;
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
            publication: ::core::default::Default::default(),
        }
    }
    pub fn with_appearance(
        mut self,
        style: impl ::core::ops::Fn(
            &VerdantTextFieldProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantTextFieldProjection {
        VerdantTextFieldProjection {
            label: ::std::string::String::from((&self.props.label).as_str()),
            readOnly: *&self.props.readOnly,
            disabled: *&self.props.disabled,
            value: ::std::string::String::from((&self.field_0).as_str()),
            composing: *&self.field_1,
            selStartUtf16: *&self.field_2,
            selEndUtf16: *&self.field_3,
            selectionReversed: *&self.field_4,
            focused: *&self.field_5,
            typingCoalescing: *&self.field_6,
            isEmpty: ((&self.field_0).as_str()) == (""),
            hasSelection: Self::__pui_f19_b0(&self.field_2, &self.field_3),
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantTextFieldProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantTextFieldCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantTextFieldProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.label) != (props.label)
            || (self.props.readOnly) != (props.readOnly)
            || (self.props.disabled) != (props.disabled);
        self.props = props;
        if changed {
            cx.notify();
            self.publication.after_effects(cx, Self::__pui_resume);
        }
    }
    pub fn actions<'a, 'app>(
        &'a mut self,
        cx: &'a mut ::gpui::Context<'app, Self>,
    ) -> VerdantTextFieldActions<'a, 'app> {
        VerdantTextFieldActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantTextFieldCommand,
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
        command: VerdantTextFieldCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantTextFieldCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantTextFieldCommand::Action20(
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                argument_4,
            ) => {
                let mut changed = false;
                {
                    let next = ::std::string::String::from((argument_0).as_str());
                    changed |= (self.field_0) != (next);
                    self.field_0 = next;
                }
                {
                    let next = argument_1;
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
                    self.field_2 = next;
                }
                {
                    let next = argument_2;
                    changed
                        |= ((self.field_3).to_bits() != (next).to_bits())
                            && !((self.field_3).is_nan() && (next).is_nan());
                    self.field_3 = next;
                }
                {
                    let next = false;
                    changed |= (self.field_4) != (next);
                    self.field_4 = next;
                }
                {
                    let next = argument_3;
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                {
                    let next = argument_4;
                    changed |= (self.field_6) != (next);
                    self.field_6 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantTextFieldCommand::Action21(
                argument_0,
                argument_1,
                argument_2,
                argument_3,
                argument_4,
                argument_5,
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
                let mut pending_3 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_3,
                );
                let mut pending_4 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_4,
                );
                let mut pending_5 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_5,
                );
                let mut pending_6 = ::proto_ui_gpui_support::PendingWrite::new(
                    &self.field_6,
                );
                let mut signals = ::std::vec::Vec::new();
                if let ::core::result::Result::Err(failure) = Self::__pui_f21_b0(
                    (argument_0).as_str(),
                    argument_1,
                    argument_2,
                    argument_3,
                    argument_4,
                    argument_5,
                    &self.props.disabled,
                    &self.props.readOnly,
                    &mut pending_0,
                    &mut pending_1,
                    &mut pending_2,
                    &mut pending_3,
                    &mut pending_4,
                    &mut pending_5,
                    &mut pending_6,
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
                if let ::core::option::Option::Some(next) = pending_5.finish() {
                    changed |= (self.field_5) != (next);
                    self.field_5 = next;
                }
                if let ::core::option::Option::Some(next) = pending_6.finish() {
                    changed |= (self.field_6) != (next);
                    self.field_6 = next;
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
            VerdantTextFieldCommand::Action22() => {
                let mut changed = false;
                if !(*&self.field_1) {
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
                    let next = false;
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                {
                    let signal = VerdantTextFieldSignal::compositionEnded(VerdantTextFieldData1 {
                        value: ::std::string::String::from((&self.field_0).as_str()),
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
            VerdantTextFieldCommand::Action23(argument_0, argument_1, argument_2) => {
                let mut changed = false;
                {
                    let next = argument_0;
                    changed
                        |= ((self.field_2).to_bits() != (next).to_bits())
                            && !((self.field_2).is_nan() && (next).is_nan());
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
                    let next = argument_2;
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
            VerdantTextFieldCommand::Action24(argument_0) => {
                let mut changed = false;
                {
                    let next = argument_0;
                    changed |= (self.field_5) != (next);
                    self.field_5 = next;
                }
                {
                    if changed {
                        cx.notify();
                    }
                    ::proto_ui_gpui_support::ActionOutcome::Committed
                }
            }
            VerdantTextFieldCommand::Action25() => {
                let signal = VerdantTextFieldSignal::submitted(VerdantTextFieldData1 {
                    value: ::std::string::String::from((&self.field_0).as_str()),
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
            VerdantTextFieldCommand::Action26() => {
                let signal = VerdantTextFieldSignal::canceled(VerdantTextFieldData1 {
                    value: ::std::string::String::from((&self.field_0).as_str()),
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
            VerdantTextFieldCommand::Action27(argument_0) => {
                let local_1: ::std::string::String = ::std::string::String::from(
                    (&self.field_0).as_str(),
                );
                {
                    let signal = VerdantTextFieldSignal::advanced(VerdantTextFieldData2 {
                        value: ::std::string::String::from((local_1).as_str()),
                        forward: argument_0,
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
            VerdantTextFieldCommand::Action28() => {
                let mut changed = false;
                {
                    let next = false;
                    changed |= (self.field_5) != (next);
                    self.field_5 = next;
                }
                {
                    let next = false;
                    changed |= (self.field_1) != (next);
                    self.field_1 = next;
                }
                if *&self.props.commitOnBlur {
                    {
                        let signal = VerdantTextFieldSignal::blurred(VerdantTextFieldData1 {
                            value: ::std::string::String::from((&self.field_0).as_str()),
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
            VerdantTextFieldCommand::Action29(argument_0, argument_1, argument_2) => {
                let local_3: ::std::string::String = ::std::string::String::from(
                    (&self.field_0).as_str(),
                );
                {
                    let signal = VerdantTextFieldSignal::navigated(VerdantTextFieldData3 {
                        key: ::std::string::String::from((argument_0).as_str()),
                        value: ::std::string::String::from((local_3).as_str()),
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
impl ::gpui::Render for VerdantTextField {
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
        //Proto "text region" at "proto-ui-04/src/text-field.proto.ts":6017-6036.
        let text_1 = ::gpui::SharedString::from(
            ::std::string::String::from((&self.field_0).as_str()),
        );
        {
            //Proto "div" at "proto-ui-04/src/text-field.proto.ts":5993-6038.
            let mut node = ::gpui::div();
            if let ::core::option::Option::Some(appearance) = &self.appearance {
                appearance(&self.projection(), node.style());
            }
            node = node
                .child(
                    ::gpui::Text::new(
                        ("VerdantTextField/1", cx.entity_id()).into(),
                        text_1,
                    ),
                );
            node
        }
    }
}
