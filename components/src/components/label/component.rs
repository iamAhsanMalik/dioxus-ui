use dioxus::prelude::*;
use dioxus_primitives::Label;
#[css_module("/src/components/label/style.css")]
pub struct Styles;

#[component]
pub fn Label(props: Label::RootProps) -> Element {
    rsx! {
        Label::Root {
            class: Styles::dx_label,
            html_for: props.html_for,
            required: props.required,
            optional_hint: props.optional_hint,
            attributes: props.attributes,
            {props.children}
        }
    }
}
