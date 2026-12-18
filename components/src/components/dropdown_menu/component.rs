use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;
use dioxus_primitives::Menu;

#[css_module("/src/components/dropdown_menu/style.css")]
pub struct Styles;

#[component]
pub fn DropdownMenu(props: Menu::RootProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_dropdown_menu,
    });
    let merged = merge_attributes(vec![base, props.attributes.clone()]);

    rsx! {
        Menu::Root {
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            disabled: props.disabled,
            roving_loop: props.roving_loop,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn DropdownMenuTrigger(props: Menu::TriggerProps) -> Element {
    let base = attributes!(button {
        class: Styles::dx_dropdown_menu_trigger,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Menu::Trigger { as: props.r#as, attributes: merged, {props.children} }
    }
}

#[component]
pub fn DropdownMenuContent(props: Menu::PopupProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_dropdown_menu_content,
    });
    let merged = merge_attributes(vec![base, props.attributes.clone()]);

    rsx! {
        Menu::Popup { id: props.id, attributes: merged, {props.children} }
    }
}

#[component]
pub fn DropdownMenuItem<T: Clone + PartialEq + 'static>(props: Menu::ItemProps<T>) -> Element {
    let base = attributes!(div {
        class: Styles::dx_dropdown_menu_item,
    });
    let merged = merge_attributes(vec![base, props.attributes.clone()]);

    rsx! {
        Menu::Item {
            disabled: props.disabled,
            value: props.value,
            index: props.index,
            on_select: props.on_select,
            attributes: merged,
            {props.children}
        }
    }
}
