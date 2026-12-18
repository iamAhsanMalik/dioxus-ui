use dioxus::prelude::*;
pub use dioxus_primitives::Editor::{count_lines, end_line_col};
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, Editor as EditorPrimitive,
};

#[css_module("/src/components/editor/style.css")]
pub struct Styles;

#[component]
pub fn Editor(mut props: EditorPrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_editor
        }),
        props.attributes,
    ]);
    EditorPrimitive::Root(props)
}

#[component]
pub fn EditorToolbar(mut props: EditorPrimitive::ToolbarProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_editor_toolbar
        }),
        props.attributes,
    ]);
    EditorPrimitive::Toolbar(props)
}

#[component]
pub fn EditorBody(mut props: EditorPrimitive::BodyProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_editor_body
        }),
        props.attributes,
    ]);
    EditorPrimitive::Body(props)
}

#[component]
pub fn EditorGutter(mut props: EditorPrimitive::GutterProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_editor_gutter
        }),
        props.attributes,
    ]);
    EditorPrimitive::Gutter(props)
}

#[component]
pub fn EditorInput(mut props: EditorPrimitive::InputProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(textarea {
            class: Styles::dx_editor_input
        }),
        props.attributes,
    ]);
    EditorPrimitive::Input(props)
}

#[component]
pub fn EditorStatus(mut props: EditorPrimitive::StatusProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_editor_status
        }),
        props.attributes,
    ]);
    EditorPrimitive::Status(props)
}
