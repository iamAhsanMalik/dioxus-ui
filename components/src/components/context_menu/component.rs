use dioxus::prelude::*;
use dioxus_primitives::ContextMenu;

#[css_module("/src/components/context_menu/style.css")]
pub struct Styles;

#[component]
pub fn ContextMenu(props: ContextMenu::RootProps) -> Element {
    rsx! {
        ContextMenu::Root {
            disabled: props.disabled,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            roving_loop: props.roving_loop,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn ContextMenuTrigger(props: ContextMenu::TriggerProps) -> Element {
    rsx! {
        ContextMenu::Trigger {
            padding: "20px",
            background: "var(--primary-color)",
            border: "1px dashed var(--primary-color-6)",
            border_radius: ".5rem",
            cursor: "context-menu",
            user_select: "none",
            text_align: "center",
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn ContextMenuContent(props: ContextMenu::PopupProps) -> Element {
    rsx! {
        ContextMenu::Popup {
            class: Styles::dx_context_menu_content,
            id: props.id,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn ContextMenuItem(props: ContextMenu::ItemProps) -> Element {
    rsx! {
        ContextMenu::Item {
            class: Styles::dx_context_menu_item,
            disabled: props.disabled,
            value: props.value,
            index: props.index,
            on_select: props.on_select,
            attributes: props.attributes,
            {props.children}
        }
    }
}
