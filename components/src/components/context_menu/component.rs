use dioxus::prelude::*;
use dioxus_icons::lucide::Check;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes, ContextMenu};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContextMenuItemIntent {
    #[default]
    Default,
    Destructive,
    Warning,
}

impl ContextMenuItemIntent {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
            Self::Warning => "warning",
        }
    }
}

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

#[derive(Props, Clone, PartialEq)]
pub struct StyledContextMenuTriggerProps {
    #[props(default)]
    pub plain: bool,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn ContextMenuTrigger(props: StyledContextMenuTriggerProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_context_menu_trigger,
        "data-plain": if props.plain { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        ContextMenu::Trigger {
            attributes: merged,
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
pub fn ContextMenuGroup(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_context_menu_group, role: "group", {children} }
    }
}

#[component]
pub fn ContextMenuLabel(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_context_menu_label, {children} }
    }
}

#[component]
pub fn ContextMenuSeparator() -> Element {
    rsx! {
        div { class: Styles::dx_context_menu_separator, role: "separator" }
    }
}

#[component]
pub fn ContextMenuShortcut(children: Element) -> Element {
    rsx! {
        kbd { class: Styles::dx_context_menu_shortcut, {children} }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct StyledContextMenuItemProps {
    pub value: String,
    pub index: ReadSignal<usize>,
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    #[props(default)]
    pub on_select: Callback<String>,
    #[props(default)]
    pub intent: ContextMenuItemIntent,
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
pub fn ContextMenuItem(props: StyledContextMenuItemProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_context_menu_item,
        "data-intent": props.intent.as_str(),
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        ContextMenu::Item {
            disabled: props.disabled,
            value: props.value,
            index: props.index,
            on_select: props.on_select,
            attributes: merged,
            if let Some(icon) = props.icon {
                span { class: Styles::dx_context_menu_icon, aria_hidden: "true", {icon} }
            }
            span { class: Styles::dx_context_menu_body,
                span { class: Styles::dx_context_menu_title, {props.children} }
                if let Some(desc) = props.description {
                    span { class: Styles::dx_context_menu_desc, {desc} }
                }
            }
            if let Some(sc) = props.shortcut {
                kbd { class: Styles::dx_context_menu_shortcut, {sc} }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ContextMenuCheckboxItemProps {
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
pub fn ContextMenuCheckboxItem(props: ContextMenuCheckboxItemProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            role: "menuitemcheckbox",
            class: Styles::dx_context_menu_item,
            aria_checked: if props.checked { "true" } else { "false" },
            "data-checked": if props.checked { "true" } else { "false" },
            disabled: props.disabled,
            onclick: move |_| props.on_checked_change.call(!props.checked),
            span { class: Styles::dx_context_menu_check_slot, aria_hidden: "true",
                if props.checked {
                    Check { size: "15px" }
                }
            }
            span { class: Styles::dx_context_menu_body,
                span { class: Styles::dx_context_menu_title, {props.children} }
            }
            if let Some(sc) = props.shortcut {
                kbd { class: Styles::dx_context_menu_shortcut, {sc} }
            }
        }
    }
}
