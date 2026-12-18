use dioxus::prelude::*;
pub use dioxus_primitives::List::matches_list_query;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes, List as ListPrimitive};

#[css_module("/src/components/list/style.css")]
pub struct Styles;

#[component]
pub fn List(mut props: ListPrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_list
        }),
        props.attributes,
    ]);
    ListPrimitive::Root(props)
}

#[component]
pub fn ListSearch(mut props: ListPrimitive::SearchProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(input {
            class: Styles::dx_list_search
        }),
        props.attributes,
    ]);
    ListPrimitive::Search(props)
}

#[component]
pub fn ListContent(mut props: ListPrimitive::ContentProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_list_content
        }),
        props.attributes,
    ]);
    ListPrimitive::Content(props)
}

#[component]
pub fn ListSection(mut props: ListPrimitive::SectionProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_list_section
        }),
        props.attributes,
    ]);
    ListPrimitive::Section(props)
}

#[component]
pub fn ListSectionHeader(mut props: ListPrimitive::SectionHeaderProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_list_section_header
        }),
        props.attributes,
    ]);
    ListPrimitive::SectionHeader(props)
}

#[component]
pub fn ListSectionFooter(mut props: ListPrimitive::SectionFooterProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_list_section_footer
        }),
        props.attributes,
    ]);
    ListPrimitive::SectionFooter(props)
}

#[component]
pub fn ListItem(mut props: ListPrimitive::ItemProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_list_item
        }),
        props.attributes,
    ]);
    ListPrimitive::Item(props)
}

#[component]
pub fn ListEmpty(mut props: ListPrimitive::EmptyProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_list_empty
        }),
        props.attributes,
    ]);
    ListPrimitive::Empty(props)
}
