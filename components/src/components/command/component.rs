use dioxus::prelude::*;
use dioxus_icons::lucide::Search;
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, Command as CommandPrimitive,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CommandItemIntent {
    #[default]
    Default,
    Destructive,
}

impl CommandItemIntent {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
        }
    }
}

#[css_module("/src/components/command/style.css")]
pub struct Styles;

#[component]
pub fn Command(props: CommandPrimitive::RootProps) -> Element {
    rsx! {
        CommandPrimitive::Root {
            class: Styles::dx_command,
            list_id: props.list_id,
            default_query: props.default_query,
            loop_navigation: props.loop_navigation,
            on_select: props.on_select,
            on_query_change: props.on_query_change,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct CommandDialogProps {
    pub open: bool,
    #[props(default)]
    pub on_open_change: Callback<bool>,
    #[props(default = "Command Palette".to_string())]
    pub aria_label: String,
    pub children: Element,
}

#[component]
pub fn CommandDialog(props: CommandDialogProps) -> Element {
    if !props.open {
        return rsx! {};
    }

    rsx! {
        div {
            class: Styles::dx_command_backdrop,
            role: "dialog",
            aria_modal: "true",
            aria_label: props.aria_label,
            tabindex: -1,
            onclick: move |_| props.on_open_change.call(false),
            onkeydown: move |evt| {
                if evt.key() == Key::Named(NamedKey::Escape) {
                    props.on_open_change.call(false);
                }
            },
            div {
                class: Styles::dx_command_dialog,
                onclick: move |evt| evt.stop_propagation(),
                {props.children}
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct StyledCommandInputProps {
    #[props(default = "Type a command or search...".to_string())]
    pub placeholder: String,
    #[props(default)]
    pub on_value_change: Callback<String>,
    #[props(default)]
    pub loading: bool,
    #[props(default)]
    pub shortcut_hint: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
pub fn CommandInput(props: StyledCommandInputProps) -> Element {
    rsx! {
        div { class: Styles::dx_command_input_wrap,
            Search { class: Styles::dx_command_search_icon, size: "16px" }
            CommandPrimitive::Input {
                class: Styles::dx_command_input,
                placeholder: props.placeholder,
                on_value_change: props.on_value_change,
                attributes: props.attributes,
            }
            if props.loading {
                span { class: Styles::dx_command_spinner, aria_hidden: "true" }
            } else if let Some(hint) = props.shortcut_hint {
                kbd { class: Styles::dx_command_shortcut, {hint} }
            }
        }
    }
}

#[component]
pub fn CommandList(props: CommandPrimitive::ListProps) -> Element {
    rsx! {
        CommandPrimitive::List {
            class: Styles::dx_command_list,
            aria_label: props.aria_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CommandEmpty(props: CommandPrimitive::EmptyProps) -> Element {
    rsx! {
        CommandPrimitive::Empty {
            class: Styles::dx_command_empty,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CommandGroup(props: CommandPrimitive::GroupProps) -> Element {
    rsx! {
        CommandPrimitive::Group {
            class: Styles::dx_command_group,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CommandGroupLabel(props: CommandPrimitive::GroupLabelProps) -> Element {
    rsx! {
        CommandPrimitive::GroupLabel {
            class: Styles::dx_command_group_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct StyledCommandItemProps {
    pub value: String,
    #[props(default)]
    pub keywords: Option<String>,
    #[props(default)]
    pub disabled: bool,
    #[props(default)]
    pub on_select: Callback<String>,
    #[props(default)]
    pub intent: CommandItemIntent,
    #[props(default)]
    pub icon: Option<Element>,
    #[props(default)]
    pub description: Option<String>,
    #[props(default)]
    pub shortcut: Option<String>,
    #[props(default)]
    pub badge: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn CommandItem(props: StyledCommandItemProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_command_item,
        "data-intent": props.intent.as_str(),
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        CommandPrimitive::Item {
            value: props.value,
            keywords: props.keywords,
            disabled: props.disabled,
            on_select: props.on_select,
            attributes: merged,
            if let Some(icon) = props.icon {
                span { class: Styles::dx_command_item_icon, aria_hidden: "true", {icon} }
            }
            span { class: Styles::dx_command_item_body,
                span { class: Styles::dx_command_item_title, {props.children} }
                if let Some(desc) = props.description {
                    span { class: Styles::dx_command_item_desc, {desc} }
                }
            }
            if let Some(badge) = props.badge {
                span { class: Styles::dx_command_item_badge, {badge} }
            }
            if let Some(sc) = props.shortcut {
                kbd { class: Styles::dx_command_shortcut, {sc} }
            }
        }
    }
}

#[component]
pub fn CommandShortcut(children: Element) -> Element {
    rsx! {
        kbd { class: Styles::dx_command_shortcut, {children} }
    }
}

#[component]
pub fn CommandSeparator(props: CommandPrimitive::SeparatorProps) -> Element {
    rsx! {
        CommandPrimitive::Separator {
            class: Styles::dx_command_separator,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn CommandFooter(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_command_footer, {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::combobox::{
        Combobox, ComboboxActionButton, ComboboxActionVariant, ComboboxCreateOption,
        ComboboxFooter, ComboboxFooterRow, ComboboxGroup, ComboboxGroupLabel, ComboboxOption,
        ComboboxScopeCombobox, ComboboxScopePills, ComboboxSeparator, ComboboxSize, ComboboxTag,
        ComboboxVariant, FilterPosition, IconPosition, ScopeStyle,
    };
    use crate::components::context_menu::{
        ContextMenu, ContextMenuCheckboxItem, ContextMenuContent, ContextMenuGroup,
        ContextMenuItem, ContextMenuItemIntent, ContextMenuLabel, ContextMenuSeparator,
        ContextMenuTrigger,
    };
    use crate::components::dropdown_menu::{
        DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuGroup,
        DropdownMenuHeader, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioItem,
        DropdownMenuSeparator, DropdownMenuTrigger, MenuItemIntent,
    };
    use crate::components::select::{
        Select, SelectActionButton, SelectActionVariant, SelectFooter, SelectFooterRow,
        SelectGroup, SelectGroupLabel, SelectMulti, SelectOption, SelectSearchInput,
        SelectSeparator, SelectSize, SelectVariant,
    };

    #[test]
    fn batch9_menus_and_selection_render_all_variants_and_slots_via_ssr() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Select::<String> {
                    size: SelectSize::Lg,
                    variant: SelectVariant::Filled,
                    invalid: true,
                    loading: true,
                    full_width: true,
                    placeholder: Some("Choose framework".to_string()),
                    error_message: Some("Required".to_string()),
                    SelectGroup {
                        SelectGroupLabel { "Frontend" }
                        SelectOption::<String> {
                            index: 0usize,
                            value: "dioxus".to_string(),
                            description: Some("Rust UI".to_string()),
                            badge: Some("v0.8".to_string()),
                            "Dioxus"
                        }
                        SelectSeparator {}
                    }
                }
                SelectMulti::<String> {
                    size: SelectSize::Md,
                    variant: SelectVariant::Outline,
                    clearable: true,
                    full_width: true,
                    header: Some(rsx! { SelectSearchInput { placeholder: "Filter workspaces...".to_string() } }),
                    footer: Some(rsx! {
                        SelectFooter {
                            SelectActionButton { variant: SelectActionVariant::Primary, full_width: true, "Launch New Site" }
                            SelectFooterRow {
                                SelectActionButton { variant: SelectActionVariant::Secondary, "New Workspace" }
                                SelectActionButton { variant: SelectActionVariant::Secondary, "Manage Fleet" }
                            }
                        }
                    }),
                    SelectOption::<String> {
                        index: 0usize,
                        value: "portfolio".to_string(),
                        subtitle_badge: Some("Portfolio".to_string()),
                        description: Some("ahsan.selfima.com".to_string()),
                        "Portfolio"
                    }
                }
                Combobox::<String> {
                    size: ComboboxSize::Sm,
                    variant: ComboboxVariant::Outline,
                    icon_position: IconPosition::Right,
                    filter_position: FilterPosition::Left,
                    scope_slot: Some(rsx! {
                        ComboboxScopeCombobox {
                            scopes: vec!["All Fields".into(), "Core".into(), "Media".into()],
                            style: ScopeStyle::Attached,
                            position: FilterPosition::Right,
                        }
                    }),
                    header: Some(rsx! {
                        ComboboxScopePills {
                            scopes: vec!["All Fields".into(), "Core".into(), "Media".into()],
                        }
                    }),
                    shortcut_key: Some("⌘K".to_string()),
                    tags: Some(rsx! { ComboboxTag { label: "dioxus".to_string(), removable: true } }),
                    footer: Some(rsx! {
                        ComboboxFooter {
                            ComboboxActionButton { variant: ComboboxActionVariant::Primary, full_width: true, "Add Workspace" }
                            ComboboxFooterRow {
                                ComboboxActionButton { variant: ComboboxActionVariant::Secondary, "Manage" }
                            }
                        }
                    }),
                    loading: true,
                    clearable: true,
                    full_width: true,
                    helper_text: Some("Search tags".to_string()),
                    ComboboxGroup {
                        ComboboxGroupLabel { "Popular" }
                        ComboboxOption::<String> {
                            index: 0usize,
                            value: "rust".to_string(),
                            description: Some("Systems lang".to_string()),
                            badge: Some("Hot".to_string()),
                            "Rust"
                        }
                        ComboboxSeparator {}
                        ComboboxCreateOption { label: "Create new tag".to_string() }
                    }
                }
                DropdownMenu { default_open: true,
                    DropdownMenuTrigger { "Menu" }
                    DropdownMenuContent {
                        DropdownMenuHeader { "Account" }
                        DropdownMenuGroup {
                            DropdownMenuLabel { "Actions" }
                            DropdownMenuItem::<String> {
                                index: 0usize,
                                value: "delete".to_string(),
                                intent: MenuItemIntent::Destructive,
                                shortcut: Some("⌘⌫".to_string()),
                                description: Some("Permanent".to_string()),
                                "Delete"
                            }
                            DropdownMenuCheckboxItem {
                                checked: true,
                                shortcut: Some("⌘S".to_string()),
                                "Autosave"
                            }
                            DropdownMenuRadioItem {
                                selected: true,
                                "Compact"
                            }
                            DropdownMenuSeparator {}
                        }
                    }
                }
                ContextMenu { default_open: true,
                    ContextMenuTrigger { plain: true, "Right click me" }
                    ContextMenuContent {
                        ContextMenuGroup {
                            ContextMenuLabel { "Edit" }
                            ContextMenuItem {
                                index: 0usize,
                                value: "rm".to_string(),
                                intent: ContextMenuItemIntent::Destructive,
                                shortcut: Some("Del".to_string()),
                                "Remove"
                            }
                            ContextMenuCheckboxItem { checked: false, "Pin" }
                            ContextMenuSeparator {}
                        }
                    }
                }
                CommandDialog {
                    open: true,
                    Command {
                        CommandInput {
                            loading: true,
                            shortcut_hint: Some("Esc".to_string()),
                        }
                        CommandList {
                            CommandGroup {
                                CommandGroupLabel { "Navigation" }
                                CommandItem {
                                    value: "vlc".to_string(),
                                    description: Some("Open media player".to_string()),
                                    badge: Some("New".to_string()),
                                    shortcut: Some("⌘P".to_string()),
                                    intent: CommandItemIntent::Default,
                                    "VLC Player"
                                }
                                CommandSeparator {}
                            }
                            CommandEmpty { "No results" }
                        }
                        CommandFooter { "↑↓ Navigate · ↵ Select · Esc Close" }
                    }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-size="lg""#));
        assert!(html.contains(r#"data-variant="filled""#));
        assert!(html.contains(r#"data-invalid="true""#));
        assert!(html.contains("Choose framework"));
        assert!(html.contains("Create new tag"));
        assert!(html.contains(r#"role="menuitemcheckbox""#));
        assert!(html.contains(r#"role="menuitemradio""#));
        assert!(html.contains(r#"data-intent="destructive""#));
        assert!(html.contains(r#"data-plain="true""#));
        assert!(html.contains(r#"role="dialog""#));
        assert!(html.contains("VLC Player"));
        assert!(html.contains("Navigate"));
        assert!(html.contains("Launch New Site"));
        assert!(html.contains("Manage Fleet"));
        assert!(html.contains("Add Workspace"));
        assert!(html.contains(r#"data-multiple="true""#));
        assert!(html.contains("All Fields"));
        assert!(html.contains(r#"data-scope-style="attached""#));
    }
}
