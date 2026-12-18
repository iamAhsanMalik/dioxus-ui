use dioxus::prelude::*;
pub use dioxus_primitives::TextView::{parse_markdown_blocks, TextBlock};
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, TextView as TextViewPrimitive,
};

#[css_module("/src/components/text_view/style.css")]
pub struct Styles;

#[component]
pub fn TextView(mut props: TextViewPrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(article {
            class: Styles::dx_text_view
        }),
        props.attributes,
    ]);
    TextViewPrimitive::Root(props)
}

#[component]
pub fn TextViewContent(mut props: TextViewPrimitive::ContentProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_text_view_content
        }),
        props.attributes,
    ]);
    TextViewPrimitive::Content(props)
}

#[component]
pub fn TextViewCodeBlock(mut props: TextViewPrimitive::CodeBlockProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_text_view_code
        }),
        props.attributes,
    ]);
    TextViewPrimitive::CodeBlock(props)
}
