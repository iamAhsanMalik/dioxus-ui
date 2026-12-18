use dioxus::prelude::*;
pub use dioxus_primitives::Diff::{compute_line_diff, DiffLine, DiffLineKind, DiffMode};
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes, Diff as DiffPrimitive};

#[css_module("/src/components/diff/style.css")]
pub struct Styles;

#[component]
pub fn Diff(mut props: DiffPrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_diff
        }),
        props.attributes,
    ]);
    DiffPrimitive::Root(props)
}

#[component]
pub fn DiffHeader(mut props: DiffPrimitive::HeaderProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_diff_header
        }),
        props.attributes,
    ]);
    DiffPrimitive::Header(props)
}

#[component]
pub fn DiffTitle(mut props: DiffPrimitive::TitleProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(span {
            class: Styles::dx_diff_title
        }),
        props.attributes,
    ]);
    DiffPrimitive::Title(props)
}

#[component]
pub fn DiffStats(mut props: DiffPrimitive::StatsProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_diff_stats
        }),
        props.attributes,
    ]);
    DiffPrimitive::Stats(props)
}

#[component]
pub fn DiffModeToggle(mut props: DiffPrimitive::ModeToggleProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(button {
            class: Styles::dx_diff_toggle
        }),
        props.attributes,
    ]);
    DiffPrimitive::ModeToggle(props)
}

#[component]
pub fn DiffBody(mut props: DiffPrimitive::BodyProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_diff_body
        }),
        props.attributes,
    ]);
    DiffPrimitive::Body(props)
}
