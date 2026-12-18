use dioxus::prelude::*;
use dioxus_primitives::Switch;

#[css_module("/src/components/switch/style.css")]
pub struct Styles;

#[component]
pub fn Switch(props: Switch::RootProps) -> Element {
    rsx! {
        Switch::Root {
            class: Styles::dx_switch,
            checked: props.checked,
            default_checked: props.default_checked,
            disabled: props.disabled,
            required: props.required,
            name: props.name,
            value: props.value,
            on_checked_change: props.on_checked_change,
            attributes: props.attributes,
            Switch::Thumb { class: Styles::dx_switch_thumb }
        }
    }
}
