use dioxus::prelude::*;
use dioxus_primitives::Drawer as DrawerPrimitive;
pub use dioxus_primitives::Drawer::DrawerSide;

#[css_module("/src/components/drawer/style.css")]
pub struct Styles;

#[component]
pub fn Drawer(props: DrawerPrimitive::RootProps) -> Element {
    rsx! {
        DrawerPrimitive::Root {
            class: Styles::dx_drawer,
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            side: props.side,
            modal: props.modal,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn DrawerTrigger(props: DrawerPrimitive::TriggerProps) -> Element {
    rsx! {
        DrawerPrimitive::Trigger {
            class: Styles::dx_drawer_trigger,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn DrawerBackdrop(props: DrawerPrimitive::BackdropProps) -> Element {
    rsx! {
        DrawerPrimitive::Backdrop {
            class: Styles::dx_drawer_backdrop,
            close_on_click: props.close_on_click,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn DrawerContent(props: DrawerPrimitive::PopupProps) -> Element {
    rsx! {
        DrawerPrimitive::Popup {
            class: Styles::dx_drawer_content,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn DrawerHandle(props: DrawerPrimitive::HandleProps) -> Element {
    rsx! {
        DrawerPrimitive::Handle {
            class: Styles::dx_drawer_handle,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn DrawerTitle(props: DrawerPrimitive::TitleProps) -> Element {
    rsx! {
        DrawerPrimitive::Title {
            class: Styles::dx_drawer_title,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn DrawerDescription(props: DrawerPrimitive::DescriptionProps) -> Element {
    rsx! {
        DrawerPrimitive::Description {
            class: Styles::dx_drawer_description,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn DrawerClose(props: DrawerPrimitive::CloseProps) -> Element {
    rsx! {
        DrawerPrimitive::Close {
            class: Styles::dx_drawer_close,
            attributes: props.attributes,
            {props.children}
        }
    }
}
