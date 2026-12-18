use dioxus::prelude::*;

#[css_module("/src/components/aspect_ratio/style.css")]
pub struct Styles;

#[component]
pub fn AspectRatio(props: dioxus_primitives::AspectRatio::RootProps) -> Element {
    dioxus_primitives::AspectRatio::Root(props)
}
