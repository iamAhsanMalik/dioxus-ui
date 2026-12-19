use dioxus::prelude::*;
use dioxus_primitives::ToggleGroup;

#[css_module("/src/components/toggle_group/style.css")]
pub struct Styles;

#[component]
pub fn ToggleGroup(props: ToggleGroup::RootProps) -> Element {
    rsx! {
        ToggleGroup::Root {
            class: Styles::dx_toggle_group,
            default_pressed: props.default_pressed,
            pressed: props.pressed,
            on_pressed_change: props.on_pressed_change,
            disabled: props.disabled,
            allow_multiple_pressed: props.allow_multiple_pressed,
            horizontal: props.horizontal,
            roving_loop: props.roving_loop,
            aria_label: props.aria_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn ToggleItem(props: ToggleGroup::ItemProps) -> Element {
    rsx! {
        ToggleGroup::Item {
            class: Styles::dx_toggle_item,
            index: props.index,
            disabled: props.disabled,
            attributes: props.attributes,
            {props.children}
        }
    }
}
