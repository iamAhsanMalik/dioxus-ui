use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/aspect_ratio/style.css")]
pub struct Styles;

#[component]
pub fn AspectRatio(
    #[props(default = 1.0)] ratio: f64,
    #[props(default)] object_fit: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = if let Some(fit) = object_fit.as_deref() {
        let style = format!("position: absolute; inset: 0; object-fit: {fit};");
        attributes!(div {
            class: Styles::dx_aspect_ratio_container,
            style,
        })
    } else {
        attributes!(div {
            class: Styles::dx_aspect_ratio_container,
        })
    };
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        dioxus_primitives::AspectRatio::Root {
            ratio,
            attributes: merged,
            {children}
        }
    }
}
