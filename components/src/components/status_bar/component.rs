use dioxus::prelude::*;
use dioxus_primitives::StatusBar as StatusBarPrimitive;
pub use dioxus_primitives::StatusBar::StatusSectionAlign;

#[css_module("/src/components/status_bar/style.css")]
pub struct Styles;

#[component]
pub fn StatusBar(props: StatusBarPrimitive::RootProps) -> Element {
    rsx! {
        StatusBarPrimitive::Root {
            class: Styles::dx_status_bar,
            aria_label: props.aria_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn StatusBarSection(props: StatusBarPrimitive::SectionProps) -> Element {
    rsx! {
        StatusBarPrimitive::Section {
            class: Styles::dx_status_section,
            align: props.align,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn StatusBarItem(props: StatusBarPrimitive::ItemProps) -> Element {
    rsx! {
        StatusBarPrimitive::Item {
            class: Styles::dx_status_item,
            onclick: props.onclick,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn StatusBarSeparator(props: StatusBarPrimitive::SeparatorProps) -> Element {
    rsx! {
        StatusBarPrimitive::Separator {
            class: Styles::dx_status_separator,
            attributes: props.attributes,
        }
    }
}
