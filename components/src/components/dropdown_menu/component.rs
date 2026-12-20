use dioxus::prelude::*;
use dioxus_icons::lucide::Check;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;
use dioxus_primitives::Menu;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuItemIntent {
    #[default]
    Default,
    Destructive,
    Warning,
    Success,
}

impl MenuItemIntent {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
            Self::Warning => "warning",
            Self::Success => "success",
        }
    }
}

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
pub fn DropdownMenuHeader(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_dropdown_menu_header, {children} }
    }
}

#[component]
pub fn DropdownMenuGroup(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_dropdown_menu_group, role: "group", {children} }
    }
}

#[component]
pub fn DropdownMenuLabel(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_dropdown_menu_label, {children} }
    }
}

#[component]
pub fn DropdownMenuSeparator() -> Element {
    rsx! {
        div { class: Styles::dx_dropdown_menu_separator, role: "separator" }
    }
}

#[component]
pub fn DropdownMenuShortcut(children: Element) -> Element {
    rsx! {
        kbd { class: Styles::dx_dropdown_menu_shortcut, {children} }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct StyledDropdownMenuItemProps<T: Clone + PartialEq + 'static = String> {
    pub value: T,
    pub index: ReadSignal<usize>,
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    #[props(default)]
    pub on_select: Callback<T>,
    #[props(default)]
    pub intent: MenuItemIntent,
    #[props(default)]
    pub icon: Option<Element>,
    #[props(default)]
    pub shortcut: Option<String>,
    #[props(default)]
    pub description: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn DropdownMenuItem<T: Clone + PartialEq + 'static>(
    props: StyledDropdownMenuItemProps<T>,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_dropdown_menu_item,
        "data-intent": props.intent.as_str(),
    });
    let merged = merge_attributes(vec![base, props.attributes.clone()]);

    rsx! {
        Menu::Item {
            disabled: props.disabled,
            value: props.value,
            index: props.index,
            on_select: props.on_select,
            attributes: merged,
            if let Some(icon) = props.icon {
                span { class: Styles::dx_dropdown_menu_icon, aria_hidden: "true", {icon} }
            }
            span { class: Styles::dx_dropdown_menu_body,
                span { class: Styles::dx_dropdown_menu_title, {props.children} }
                if let Some(desc) = props.description {
                    span { class: Styles::dx_dropdown_menu_desc, {desc} }
                }
            }
            if let Some(sc) = props.shortcut {
                kbd { class: Styles::dx_dropdown_menu_shortcut, {sc} }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct DropdownMenuCheckboxItemProps {
    pub checked: bool,
    #[props(default)]
    pub on_checked_change: Callback<bool>,
    #[props(default)]
    pub disabled: bool,
    #[props(default)]
    pub shortcut: Option<String>,
    pub children: Element,
}

#[component]
pub fn DropdownMenuCheckboxItem(props: DropdownMenuCheckboxItemProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            role: "menuitemcheckbox",
            class: Styles::dx_dropdown_menu_item,
            aria_checked: if props.checked { "true" } else { "false" },
            "data-checked": if props.checked { "true" } else { "false" },
            disabled: props.disabled,
            onclick: move |_| props.on_checked_change.call(!props.checked),
            span { class: Styles::dx_dropdown_menu_check_slot, aria_hidden: "true",
                if props.checked {
                    Check { size: "15px" }
                }
            }
            span { class: Styles::dx_dropdown_menu_body,
                span { class: Styles::dx_dropdown_menu_title, {props.children} }
            }
            if let Some(sc) = props.shortcut {
                kbd { class: Styles::dx_dropdown_menu_shortcut, {sc} }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct DropdownMenuRadioItemProps {
    pub selected: bool,
    #[props(default)]
    pub on_select: Callback<()>,
    #[props(default)]
    pub disabled: bool,
    #[props(default)]
    pub shortcut: Option<String>,
    pub children: Element,
}

#[component]
pub fn DropdownMenuRadioItem(props: DropdownMenuRadioItemProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            role: "menuitemradio",
            class: Styles::dx_dropdown_menu_item,
            aria_checked: if props.selected { "true" } else { "false" },
            "data-checked": if props.selected { "true" } else { "false" },
            disabled: props.disabled,
            onclick: move |_| props.on_select.call(()),
            span { class: Styles::dx_dropdown_menu_radio_slot, aria_hidden: "true",
                if props.selected {
                    span { class: Styles::dx_dropdown_menu_radio_dot }
                }
            }
            span { class: Styles::dx_dropdown_menu_body,
                span { class: Styles::dx_dropdown_menu_title, {props.children} }
            }
            if let Some(sc) = props.shortcut {
                kbd { class: Styles::dx_dropdown_menu_shortcut, {sc} }
            }
        }
    }
}

#[component]
pub fn DropdownMenuFooter(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_dropdown_menu_footer, {children} }
    }
}
