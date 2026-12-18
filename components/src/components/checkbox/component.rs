use dioxus::prelude::*;
use dioxus_icons::lucide::Check;
use dioxus_primitives::Checkbox;

#[css_module("/src/components/checkbox/style.css")]
pub struct Styles;

#[component]
pub fn Checkbox(props: Checkbox::RootProps) -> Element {
    rsx! {
        Checkbox::Root {
            class: Styles::dx_checkbox,
            checked: props.checked,
            default_checked: props.default_checked,
            required: props.required,
            disabled: props.disabled,
            name: props.name,
            value: props.value,
            on_checked_change: props.on_checked_change,
            attributes: props.attributes,
            Checkbox::Indicator { class: Styles::dx_checkbox_indicator,
                Check { size: "1rem" }
            }
        }
    }
}
