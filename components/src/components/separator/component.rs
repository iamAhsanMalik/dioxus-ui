use dioxus::prelude::*;
use dioxus_primitives::Separator;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/separator/style.css")]
pub struct Styles;

#[component]
pub fn Separator(props: Separator::RootProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_separator,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Separator::Root {
            horizontal: props.horizontal,
            decorative: props.decorative,
            attributes: merged,
            {props.children}
        }
    }
}
