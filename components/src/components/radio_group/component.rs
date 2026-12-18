use dioxus::prelude::*;
use dioxus_primitives::RadioGroup;

#[css_module("/src/components/radio_group/style.css")]
pub struct Styles;

#[component]
pub fn RadioGroup(props: RadioGroup::RootProps) -> Element {
    rsx! {
        RadioGroup::Root {
            class: Styles::dx_radio_group,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            disabled: props.disabled,
            required: props.required,
            name: props.name,
            horizontal: props.horizontal,
            roving_loop: props.roving_loop,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn RadioItem(props: RadioGroup::ItemProps) -> Element {
    rsx! {
        RadioGroup::Item {
            class: Styles::dx_radio_item.to_string(),
            value: props.value,
            index: props.index,
            disabled: props.disabled,
            attributes: props.attributes,
            {props.children}
        }
    }
}
