use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use dioxus_primitives::Navbar;
#[css_module("/src/components/navbar/style.css")]
pub struct Styles;

#[component]
pub fn Navbar(props: Navbar::RootProps) -> Element {
    rsx! {
        Navbar::Root {
            class: Styles::dx_navbar,
            disabled: props.disabled,
            roving_loop: props.roving_loop,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn NavbarNav(props: Navbar::NavProps) -> Element {
    rsx! {
        Navbar::Nav {
            class: Styles::dx_navbar_nav,
            index: props.index,
            disabled: props.disabled,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn NavbarTrigger(props: Navbar::TriggerProps) -> Element {
    rsx! {
        Navbar::Trigger { class: Styles::dx_navbar_trigger, attributes: props.attributes,
            {props.children}
            ChevronDown {
                class: Styles::dx_navbar_expand_icon,
                size: "20px",
                stroke: "var(--secondary-color-4)",
            }
        }
    }
}

#[component]
pub fn NavbarContent(props: Navbar::PopupProps) -> Element {
    rsx! {
        Navbar::Popup {
            class: Styles::dx_navbar_content,
            id: props.id,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn NavbarItem(props: Navbar::ItemProps) -> Element {
    rsx! {
        Navbar::Item {
            class: Styles::dx_navbar_item.to_string(),
            index: props.index,
            value: props.value,
            disabled: props.disabled,
            new_tab: props.new_tab,
            to: props.to,
            active_class: props.active_class,
            attributes: props.attributes,
            on_select: props.on_select,
            onclick: props.onclick,
            onclick_only: props.onclick_only,
            rel: props.rel,
            onmounted: props.onmounted,
            {props.children}
        }
    }
}
