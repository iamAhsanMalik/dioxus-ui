use dioxus::prelude::*;
use dioxus_primitives::Menubar;
#[css_module("/src/components/menubar/style.css")]
pub struct Styles;

#[component]
pub fn Menubar(props: Menubar::RootProps) -> Element {
    rsx! {
        Menubar::Root {
            class: Styles::dx_menubar,
            disabled: props.disabled,
            roving_loop: props.roving_loop,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn MenubarMenu(props: Menubar::MenuProps) -> Element {
    rsx! {
        Menubar::Menu {
            class: Styles::dx_menubar_menu,
            index: props.index,
            disabled: props.disabled,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn MenubarTrigger(props: Menubar::TriggerProps) -> Element {
    rsx! {
        Menubar::Trigger { class: Styles::dx_menubar_trigger, attributes: props.attributes, {props.children} }
    }
}

#[component]
pub fn MenubarContent(props: Menubar::PopupProps) -> Element {
    rsx! {
        Menubar::Popup {
            class: Styles::dx_menubar_content,
            id: props.id,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn MenubarItem(props: Menubar::ItemProps) -> Element {
    rsx! {
        Menubar::Item {
            class: Styles::dx_menubar_item,
            index: props.index,
            value: props.value,
            disabled: props.disabled,
            on_select: props.on_select,
            attributes: props.attributes,
            {props.children}
        }
    }
}
