use dioxus::prelude::*;
pub use dioxus_primitives::Bubble::{BubblePlacement, BubbleVariant};
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, Bubble as BubblePrimitive,
};

#[css_module("/src/components/bubble/style.css")]
pub struct Styles;

#[component]
pub fn Bubble(mut props: BubblePrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_bubble
        }),
        props.attributes,
    ]);
    BubblePrimitive::Root(props)
}

#[component]
pub fn BubbleAvatar(mut props: BubblePrimitive::AvatarProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_bubble_avatar
        }),
        props.attributes,
    ]);
    BubblePrimitive::Avatar(props)
}

#[component]
pub fn BubbleHeader(mut props: BubblePrimitive::HeaderProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_bubble_header
        }),
        props.attributes,
    ]);
    BubblePrimitive::Header(props)
}

#[component]
pub fn BubbleContent(mut props: BubblePrimitive::ContentProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_bubble_content
        }),
        props.attributes,
    ]);
    BubblePrimitive::Content(props)
}

#[component]
pub fn BubbleFooter(mut props: BubblePrimitive::FooterProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_bubble_footer
        }),
        props.attributes,
    ]);
    BubblePrimitive::Footer(props)
}

#[component]
pub fn BubbleTyping(mut props: BubblePrimitive::TypingProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_bubble_typing
        }),
        props.attributes,
    ]);
    BubblePrimitive::Typing(props)
}
