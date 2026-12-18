use dioxus::prelude::*;
use dioxus_primitives::Kbd as KbdPrimitive;

#[css_module("/src/components/kbd/style.css")]
pub struct Styles;

#[component]
pub fn Kbd(props: KbdPrimitive::RootProps) -> Element {
    rsx! {
        KbdPrimitive::Root {
            class: Styles::dx_kbd,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn KbdGroup(props: KbdPrimitive::GroupProps) -> Element {
    rsx! {
        KbdPrimitive::Group {
            class: Styles::dx_kbd_group,
            attributes: props.attributes,
            {props.children}
        }
    }
}
