///Proto "record" at "proto-ui-04/src/runtime-status.proto.ts":1510-1527.
#[allow(non_camel_case_types, non_snake_case)]
#[derive(Clone, Debug, PartialEq)]
pub struct VerdantRuntimeStatusData0 {
    ///Proto "open" at "proto-ui-04/src/runtime-status.proto.ts":1512-1525.
    pub open: ::core::primitive::bool,
}
#[allow(dead_code, unused_variables)]
fn __pui_data_changed_0(
    left: &VerdantRuntimeStatusData0,
    right: &VerdantRuntimeStatusData0,
) -> ::core::primitive::bool {
    (left.open) != (right.open)
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantRuntimeStatusProps {
    ///Proto "label" at "proto-ui-04/src/runtime-status.proto.ts":1030-1068.
    pub label: ::std::string::String,
    ///Proto "tone" at "proto-ui-04/src/runtime-status.proto.ts":1076-1120.
    pub tone: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantRuntimeStatusProps {
    pub fn new() -> Self {
        Self {
            label: ::std::string::String::from(""),
            tone: ::std::string::String::from("neutral"),
        }
    }
}
impl ::core::default::Default for VerdantRuntimeStatusProps {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Clone, Debug)]
#[allow(non_snake_case, non_camel_case_types)]
pub struct VerdantRuntimeStatusProjection {
    label: ::std::string::String,
    tone: ::std::string::String,
}
#[allow(non_snake_case)]
impl VerdantRuntimeStatusProjection {
    ///Proto "label" at "proto-ui-04/src/runtime-status.proto.ts":1302-1340.
    pub fn label(&self) -> &::core::primitive::str {
        self.label.as_str()
    }
    ///Proto "tone" at "proto-ui-04/src/runtime-status.proto.ts":1346-1382.
    pub fn tone(&self) -> &::core::primitive::str {
        self.tone.as_str()
    }
}
///Proto "VerdantRuntimeStatus" at "proto-ui-04/src/runtime-status.proto.ts":920-1945. Authored prototype "verdant-runtime-status".
#[allow(non_camel_case_types)]
pub struct VerdantRuntimeStatus {
    props: VerdantRuntimeStatusProps,
    appearance: ::core::option::Option<
        ::std::boxed::Box<
            dyn ::core::ops::Fn(
                &VerdantRuntimeStatusProjection,
                &mut ::gpui::StyleRefinement,
            ),
        >,
    >,
    publication: ::proto_ui_gpui_support::PublicationQueue<VerdantRuntimeStatusCommand>,
    resolve_token: ::std::boxed::Box<
        dyn ::core::ops::Fn(&::core::primitive::str, &mut ::gpui::StyleRefinement),
    >,
}
#[derive(Clone, Debug)]
#[allow(non_camel_case_types)]
pub enum VerdantRuntimeStatusSignal {
    ///Proto "openDockRequest" at "proto-ui-04/src/runtime-status.proto.ts":1493-1547.
    openDockRequest(VerdantRuntimeStatusData0),
}
impl ::gpui::EventEmitter<VerdantRuntimeStatusSignal> for VerdantRuntimeStatus {}
#[allow(non_camel_case_types)]
enum VerdantRuntimeStatusCommand {
    Props(VerdantRuntimeStatusProps),
    Action4(),
}
#[allow(non_camel_case_types)]
pub struct VerdantRuntimeStatusActions<'a, 'app> {
    owner: &'a mut VerdantRuntimeStatus,
    cx: &'a mut ::gpui::Context<'app, VerdantRuntimeStatus>,
}
#[allow(non_snake_case)]
impl VerdantRuntimeStatusActions<'_, '_> {
    ///Proto "openDock" at "proto-ui-04/src/runtime-status.proto.ts":1570-1659.
    pub fn openDock(&mut self) -> ::proto_ui_gpui_support::ActionOutcome {
        self.owner.__pui_submit(VerdantRuntimeStatusCommand::Action4(), self.cx)
    }
}
#[allow(non_snake_case)]
impl VerdantRuntimeStatus {
    ///Proto "label" at "proto-ui-04/src/runtime-status.proto.ts":1302-1340.
    #[allow(unused_variables)]
    fn __pui_f0_b0(input_p0: &::std::string::String) -> ::std::string::String {
        ::std::string::String::from((input_p0).as_str())
    }
    ///Proto "tone" at "proto-ui-04/src/runtime-status.proto.ts":1346-1382.
    #[allow(unused_variables)]
    fn __pui_f1_b0(input_p1: &::std::string::String) -> ::std::string::String {
        ::std::string::String::from((input_p1).as_str())
    }
    ///Proto "chipStyle" at "proto-ui-04/src/runtime-status.proto.ts":126-189.
    #[allow(unused_variables)]
    fn __pui_f8_b1(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        {
            static TOKENS: &[::gpui::SharedString] = &[
                ::gpui::SharedString::new_static("verdant-runtime-chip"),
                ::gpui::SharedString::new_static("verdant-runtime-chip-success"),
            ];
            ::gpui::ArcCow::Borrowed(TOKENS)
        }
    }
    ///Proto "chipStyle" at "proto-ui-04/src/runtime-status.proto.ts":216-279.
    #[allow(unused_variables)]
    fn __pui_f8_b3(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        {
            static TOKENS: &[::gpui::SharedString] = &[
                ::gpui::SharedString::new_static("verdant-runtime-chip"),
                ::gpui::SharedString::new_static("verdant-runtime-chip-warning"),
            ];
            ::gpui::ArcCow::Borrowed(TOKENS)
        }
    }
    ///Proto "chipStyle" at "proto-ui-04/src/runtime-status.proto.ts":304-365.
    #[allow(unused_variables)]
    fn __pui_f8_b5(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        {
            static TOKENS: &[::gpui::SharedString] = &[
                ::gpui::SharedString::new_static("verdant-runtime-chip"),
                ::gpui::SharedString::new_static("verdant-runtime-chip-error"),
            ];
            ::gpui::ArcCow::Borrowed(TOKENS)
        }
    }
    ///Proto "chipStyle" at "proto-ui-04/src/runtime-status.proto.ts":389-449.
    #[allow(unused_variables)]
    fn __pui_f8_b7(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        {
            static TOKENS: &[::gpui::SharedString] = &[
                ::gpui::SharedString::new_static("verdant-runtime-chip"),
                ::gpui::SharedString::new_static("verdant-runtime-chip-info"),
            ];
            ::gpui::ArcCow::Borrowed(TOKENS)
        }
    }
    ///Proto "chipStyle" at "proto-ui-04/src/runtime-status.proto.ts":452-486.
    #[allow(unused_variables)]
    fn __pui_f8_b8(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        {
            static TOKENS: &[::gpui::SharedString] = &[
                ::gpui::SharedString::new_static("verdant-runtime-chip"),
            ];
            ::gpui::ArcCow::Borrowed(TOKENS)
        }
    }
    ///Proto "chipStyle" at "proto-ui-04/src/runtime-status.proto.ts":368-449.
    #[allow(unused_variables)]
    fn __pui_f8_b6(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        if (argument_0) == ("info") {
            Self::__pui_f8_b7(argument_0)
        } else {
            Self::__pui_f8_b8(argument_0)
        }
    }
    ///Proto "chipStyle" at "proto-ui-04/src/runtime-status.proto.ts":282-365.
    #[allow(unused_variables)]
    fn __pui_f8_b4(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        if (argument_0) == ("error") {
            Self::__pui_f8_b5(argument_0)
        } else {
            Self::__pui_f8_b6(argument_0)
        }
    }
    ///Proto "chipStyle" at "proto-ui-04/src/runtime-status.proto.ts":192-279.
    #[allow(unused_variables)]
    fn __pui_f8_b2(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        if (argument_0) == ("warning") {
            Self::__pui_f8_b3(argument_0)
        } else {
            Self::__pui_f8_b4(argument_0)
        }
    }
    ///Proto "chipStyle" at "proto-ui-04/src/runtime-status.proto.ts":102-189.
    #[allow(unused_variables)]
    fn __pui_f8_b0(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        if (argument_0) == ("success") {
            Self::__pui_f8_b1(argument_0)
        } else {
            Self::__pui_f8_b2(argument_0)
        }
    }
    ///Proto "chipStyle" at "proto-ui-04/src/runtime-status.proto.ts":1182-1213.
    #[allow(unused_variables)]
    fn __pui_f2_b0(
        input_p1: &::std::string::String,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        Self::__pui_f8_b0((input_p1).as_str())
    }
    ///Proto "style" at "proto-ui-04/src/runtime-status.proto.ts":1813-1831.
    #[allow(unused_variables)]
    fn __pui_f5_b0(
        input_p1: &::std::string::String,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        Self::__pui_f2_b0(input_p1)
    }
    ///Proto "dotStyle" at "proto-ui-04/src/runtime-status.proto.ts":550-611.
    #[allow(unused_variables)]
    fn __pui_f9_b1(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        {
            static TOKENS: &[::gpui::SharedString] = &[
                ::gpui::SharedString::new_static("verdant-runtime-dot"),
                ::gpui::SharedString::new_static("verdant-runtime-dot-success"),
            ];
            ::gpui::ArcCow::Borrowed(TOKENS)
        }
    }
    ///Proto "dotStyle" at "proto-ui-04/src/runtime-status.proto.ts":638-699.
    #[allow(unused_variables)]
    fn __pui_f9_b3(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        {
            static TOKENS: &[::gpui::SharedString] = &[
                ::gpui::SharedString::new_static("verdant-runtime-dot"),
                ::gpui::SharedString::new_static("verdant-runtime-dot-warning"),
            ];
            ::gpui::ArcCow::Borrowed(TOKENS)
        }
    }
    ///Proto "dotStyle" at "proto-ui-04/src/runtime-status.proto.ts":724-783.
    #[allow(unused_variables)]
    fn __pui_f9_b5(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        {
            static TOKENS: &[::gpui::SharedString] = &[
                ::gpui::SharedString::new_static("verdant-runtime-dot"),
                ::gpui::SharedString::new_static("verdant-runtime-dot-error"),
            ];
            ::gpui::ArcCow::Borrowed(TOKENS)
        }
    }
    ///Proto "dotStyle" at "proto-ui-04/src/runtime-status.proto.ts":807-865.
    #[allow(unused_variables)]
    fn __pui_f9_b7(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        {
            static TOKENS: &[::gpui::SharedString] = &[
                ::gpui::SharedString::new_static("verdant-runtime-dot"),
                ::gpui::SharedString::new_static("verdant-runtime-dot-info"),
            ];
            ::gpui::ArcCow::Borrowed(TOKENS)
        }
    }
    ///Proto "dotStyle" at "proto-ui-04/src/runtime-status.proto.ts":868-901.
    #[allow(unused_variables)]
    fn __pui_f9_b8(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        {
            static TOKENS: &[::gpui::SharedString] = &[
                ::gpui::SharedString::new_static("verdant-runtime-dot"),
            ];
            ::gpui::ArcCow::Borrowed(TOKENS)
        }
    }
    ///Proto "dotStyle" at "proto-ui-04/src/runtime-status.proto.ts":786-865.
    #[allow(unused_variables)]
    fn __pui_f9_b6(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        if (argument_0) == ("info") {
            Self::__pui_f9_b7(argument_0)
        } else {
            Self::__pui_f9_b8(argument_0)
        }
    }
    ///Proto "dotStyle" at "proto-ui-04/src/runtime-status.proto.ts":702-783.
    #[allow(unused_variables)]
    fn __pui_f9_b4(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        if (argument_0) == ("error") {
            Self::__pui_f9_b5(argument_0)
        } else {
            Self::__pui_f9_b6(argument_0)
        }
    }
    ///Proto "dotStyle" at "proto-ui-04/src/runtime-status.proto.ts":614-699.
    #[allow(unused_variables)]
    fn __pui_f9_b2(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        if (argument_0) == ("warning") {
            Self::__pui_f9_b3(argument_0)
        } else {
            Self::__pui_f9_b4(argument_0)
        }
    }
    ///Proto "dotStyle" at "proto-ui-04/src/runtime-status.proto.ts":526-611.
    #[allow(unused_variables)]
    fn __pui_f9_b0(
        argument_0: &::core::primitive::str,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        if (argument_0) == ("success") {
            Self::__pui_f9_b1(argument_0)
        } else {
            Self::__pui_f9_b2(argument_0)
        }
    }
    ///Proto "dotStyle" at "proto-ui-04/src/runtime-status.proto.ts":1265-1295.
    #[allow(unused_variables)]
    fn __pui_f3_b0(
        input_p1: &::std::string::String,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        Self::__pui_f9_b0((input_p1).as_str())
    }
    ///Proto "style" at "proto-ui-04/src/runtime-status.proto.ts":1871-1888.
    #[allow(unused_variables)]
    fn __pui_f6_b0(
        input_p1: &::std::string::String,
    ) -> ::gpui::ArcCow<'static, [::gpui::SharedString]> {
        Self::__pui_f3_b0(input_p1)
    }
    ///Proto "text" at "proto-ui-04/src/runtime-status.proto.ts":1901-1926.
    #[allow(unused_variables)]
    fn __pui_f7_b0(input_p0: &::std::string::String) -> ::std::string::String {
        ::std::string::String::from((input_p0).as_str())
    }
    ///Proto "openDock" at "proto-ui-04/src/runtime-status.proto.ts":1602-1658.
    #[allow(unused_variables)]
    fn __pui_f4_b0(signals: &mut ::std::vec::Vec<VerdantRuntimeStatusSignal>) -> () {
        signals
            .push(
                VerdantRuntimeStatusSignal::openDockRequest(VerdantRuntimeStatusData0 {
                    open: true,
                }),
            );
        ()
    }
    pub fn new(
        props: VerdantRuntimeStatusProps,
        resolve_token: impl ::core::ops::Fn(
            &::core::primitive::str,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        Self {
            props,
            appearance: ::core::option::Option::None,
            publication: ::core::default::Default::default(),
            resolve_token: ::std::boxed::Box::new(resolve_token),
        }
    }
    pub fn with_appearance(
        mut self,
        style: impl ::core::ops::Fn(
            &VerdantRuntimeStatusProjection,
            &mut ::gpui::StyleRefinement,
        ) + 'static,
    ) -> Self {
        self.appearance = ::core::option::Option::Some(::std::boxed::Box::new(style));
        self
    }
    pub fn projection(&self) -> VerdantRuntimeStatusProjection {
        VerdantRuntimeStatusProjection {
            label: Self::__pui_f0_b0(&self.props.label),
            tone: Self::__pui_f1_b0(&self.props.tone),
        }
    }
    pub fn set_props(
        &mut self,
        props: VerdantRuntimeStatusProps,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        self.__pui_submit(VerdantRuntimeStatusCommand::Props(props), cx)
    }
    fn __pui_props(
        &mut self,
        props: VerdantRuntimeStatusProps,
        cx: &mut ::gpui::Context<Self>,
    ) {
        let changed = (self.props.label) != (props.label)
            || (self.props.tone) != (props.tone);
        self.props = props;
        if changed {
            cx.notify();
            self.publication.after_effects(cx, Self::__pui_resume);
        }
    }
    pub fn actions<'a, 'app>(
        &'a mut self,
        cx: &'a mut ::gpui::Context<'app, Self>,
    ) -> VerdantRuntimeStatusActions<'a, 'app> {
        VerdantRuntimeStatusActions {
            owner: self,
            cx,
        }
    }
    fn __pui_submit(
        &mut self,
        command: VerdantRuntimeStatusCommand,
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
        command: VerdantRuntimeStatusCommand,
        cx: &mut ::gpui::Context<Self>,
    ) -> ::proto_ui_gpui_support::ActionOutcome {
        match command {
            VerdantRuntimeStatusCommand::Props(props) => {
                self.__pui_props(props, cx);
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
            VerdantRuntimeStatusCommand::Action4() => {
                let mut signals = ::std::vec::Vec::new();
                Self::__pui_f4_b0(&mut signals);
                if !signals.is_empty() {
                    for signal in signals {
                        cx.emit(signal);
                    }
                    self.publication.after_effects(cx, Self::__pui_resume);
                }
                ::proto_ui_gpui_support::ActionOutcome::Committed
            }
        }
    }
}
impl ::gpui::Render for VerdantRuntimeStatus {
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
        //Proto "text region" at "proto-ui-04/src/runtime-status.proto.ts":1901-1926.
        let text_2 = ::gpui::SharedString::from(Self::__pui_f7_b0(&self.props.label));
        {
            //Proto "button" at "proto-ui-04/src/runtime-status.proto.ts":1782-1936.
            let mut node = ::gpui::div()
                .id(("VerdantRuntimeStatus", cx.entity_id()))
                .role(::gpui::Role::Button);
            node = node.aria_label(text_2.clone());
            for token in (Self::__pui_f5_b0(&self.props.tone)).iter() {
                (self.resolve_token)(token.as_str(), node.style());
            }
            if let ::core::option::Option::Some(appearance) = &self.appearance {
                appearance(&self.projection(), node.style());
            }
            node = node.tab_index(0);
            node = node
                .on_click(
                    cx
                        .listener(|view, _: &::gpui::ClickEvent, _, cx| {
                            view.__pui_submit(
                                VerdantRuntimeStatusCommand::Action4(),
                                cx,
                            );
                        }),
                );
            node = node
                .child({
                    //Proto "i" at "proto-ui-04/src/runtime-status.proto.ts":1845-1891.
                    let mut node = ::gpui::div().flex().flex_row();
                    for token in (Self::__pui_f6_b0(&self.props.tone)).iter() {
                        (self.resolve_token)(token.as_str(), node.style());
                    }
                    node
                });
            node = node.child(text_2);
            node
        }
    }
}
