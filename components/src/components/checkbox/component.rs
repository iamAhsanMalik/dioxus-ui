use dioxus::prelude::*;
use dioxus_icons::lucide::Check;
use dioxus_primitives::Checkbox;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/checkbox/style.css")]
pub struct Styles;

#[component]
pub fn Checkbox(props: Checkbox::RootProps) -> Element {
    let base = attributes!(button {
        class: Styles::dx_checkbox,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Checkbox::Root {
            checked: props.checked,
            default_checked: props.default_checked,
            required: props.required,
            disabled: props.disabled,
            name: props.name,
            value: props.value,
            on_checked_change: props.on_checked_change,
            attributes: merged,
            Checkbox::Indicator { class: Styles::dx_checkbox_indicator,
                Check { size: "1rem" }
            }
        }
    }
}
