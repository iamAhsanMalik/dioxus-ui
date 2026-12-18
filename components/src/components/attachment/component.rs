use dioxus::prelude::*;
pub use dioxus_primitives::Attachment::AttachmentStatus;
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, Attachment as AttachmentPrimitive,
};

#[css_module("/src/components/attachment/style.css")]
pub struct Styles;

#[component]
pub fn AttachmentList(mut props: AttachmentPrimitive::ListProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_attachment_list
        }),
        props.attributes,
    ]);
    AttachmentPrimitive::List(props)
}

#[component]
pub fn AttachmentItem(mut props: AttachmentPrimitive::ItemProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_attachment_item
        }),
        props.attributes,
    ]);
    AttachmentPrimitive::Item(props)
}

#[component]
pub fn AttachmentPreview(mut props: AttachmentPrimitive::PreviewProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_attachment_preview
        }),
        props.attributes,
    ]);
    AttachmentPrimitive::Preview(props)
}

#[component]
pub fn AttachmentName(mut props: AttachmentPrimitive::NameProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(span {
            class: Styles::dx_attachment_name
        }),
        props.attributes,
    ]);
    AttachmentPrimitive::Name(props)
}

#[component]
pub fn AttachmentMeta(mut props: AttachmentPrimitive::MetaProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(span {
            class: Styles::dx_attachment_meta
        }),
        props.attributes,
    ]);
    AttachmentPrimitive::Meta(props)
}

#[component]
pub fn AttachmentProgress(mut props: AttachmentPrimitive::ProgressProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_attachment_progress
        }),
        props.attributes,
    ]);
    AttachmentPrimitive::Progress(props)
}

#[component]
pub fn AttachmentRemove(mut props: AttachmentPrimitive::RemoveProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_attachment_remove
        }),
        props.attributes,
    ]);
    AttachmentPrimitive::Remove(props)
}
