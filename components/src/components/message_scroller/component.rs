use dioxus::prelude::*;
pub use dioxus_primitives::MessageScroller::{is_at_bottom, DEFAULT_FOLLOW_THRESHOLD_PX};
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, MessageScroller as ScrollerPrimitive,
};

#[css_module("/src/components/message_scroller/style.css")]
pub struct Styles;

#[component]
pub fn MessageScroller(mut props: ScrollerPrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_message_scroller
        }),
        props.attributes,
    ]);
    ScrollerPrimitive::Root(props)
}

#[component]
pub fn MessageScrollerViewport(mut props: ScrollerPrimitive::ViewportProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_message_scroller_viewport
        }),
        props.attributes,
    ]);
    ScrollerPrimitive::Viewport(props)
}

#[component]
pub fn MessageScrollerList(mut props: ScrollerPrimitive::ListProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_message_scroller_list
        }),
        props.attributes,
    ]);
    ScrollerPrimitive::List(props)
}

#[component]
pub fn MessageScrollerJumpToBottom(mut props: ScrollerPrimitive::JumpToBottomProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_message_scroller_jump
        }),
        props.attributes,
    ]);
    ScrollerPrimitive::JumpToBottom(props)
}
