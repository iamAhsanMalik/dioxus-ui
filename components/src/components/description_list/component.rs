use dioxus::prelude::*;
use dioxus_primitives::DescriptionList as DescriptionListPrimitive;

#[css_module("/src/components/description_list/style.css")]
pub struct Styles;

#[component]
pub fn DescriptionList(props: DescriptionListPrimitive::RootProps) -> Element {
    rsx! {
        DescriptionListPrimitive::Root {
            class: Styles::dx_dl,
            columns: props.columns,
            bordered: props.bordered,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn DescriptionItem(props: DescriptionListPrimitive::ItemProps) -> Element {
    rsx! {
        DescriptionListPrimitive::Item {
            class: Styles::dx_dl_item,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn DescriptionTerm(props: DescriptionListPrimitive::TermProps) -> Element {
    rsx! {
        DescriptionListPrimitive::Term {
            class: Styles::dx_dl_term,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn DescriptionDetails(props: DescriptionListPrimitive::DetailsProps) -> Element {
    rsx! {
        DescriptionListPrimitive::Details {
            class: Styles::dx_dl_details,
            attributes: props.attributes,
            {props.children}
        }
    }
}
