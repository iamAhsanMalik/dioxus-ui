use dioxus::prelude::*;
pub use dioxus_primitives::Message::{MessageRole, MessageStatus};
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, Message as MessagePrimitive,
};

#[css_module("/src/components/message/style.css")]
pub struct Styles;

#[component]
pub fn Message(mut props: MessagePrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(article {
            class: Styles::dx_message
        }),
        props.attributes,
    ]);
    MessagePrimitive::Root(props)
}

#[component]
pub fn MessageHeader(mut props: MessagePrimitive::HeaderProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(header {
            class: Styles::dx_message_header
        }),
        props.attributes,
    ]);
    MessagePrimitive::Header(props)
}

#[component]
pub fn MessageAuthor(mut props: MessagePrimitive::AuthorProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(span {
            class: Styles::dx_message_author
        }),
        props.attributes,
    ]);
    MessagePrimitive::Author(props)
}

#[component]
pub fn MessageTimestamp(mut props: MessagePrimitive::TimestampProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(time {
            class: Styles::dx_message_timestamp
        }),
        props.attributes,
    ]);
    MessagePrimitive::Timestamp(props)
}

#[component]
pub fn MessageContent(mut props: MessagePrimitive::ContentProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_message_content
        }),
        props.attributes,
    ]);
    MessagePrimitive::Content(props)
}

#[component]
pub fn MessageActions(mut props: MessagePrimitive::ActionsProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_message_actions
        }),
        props.attributes,
    ]);
    MessagePrimitive::Actions(props)
}

#[component]
pub fn MessageAction(mut props: MessagePrimitive::ActionProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_message_action
        }),
        props.attributes,
    ]);
    MessagePrimitive::Action(props)
}
