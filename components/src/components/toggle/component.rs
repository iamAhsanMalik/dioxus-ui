use dioxus::prelude::*;
use dioxus_primitives::Toggle;

#[css_module("/src/components/toggle/style.css")]
pub struct Styles;

#[component]
pub fn Toggle(props: Toggle::RootProps) -> Element {
    rsx! {
        Toggle::Root {
            class: Styles::dx_toggle,
            pressed: props.pressed,
            default_pressed: props.default_pressed,
            disabled: props.disabled,
            on_pressed_change: props.on_pressed_change,
            onmounted: props.onmounted,
            onfocus: props.onfocus,
            onkeydown: props.onkeydown,
            attributes: props.attributes,
            {props.children}
        }
    }
}
