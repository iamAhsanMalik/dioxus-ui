use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Check, ChevronDown, ChevronsUpDown, Plus, Search, SlidersHorizontal, X,
};
use dioxus_primitives::Combobox::{self, default_combobox_filter};
pub use dioxus_primitives::SearchField::{FilterPosition, IconPosition, ScopeStyle};
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComboboxSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ComboboxSize {
    fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComboboxVariant {
    #[default]
    Default,
    Outline,
    Filled,
    Ghost,
}

impl ComboboxVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Filled => "filled",
            Self::Ghost => "ghost",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComboboxActionVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
    Destructive,
}

impl ComboboxActionVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
        }
    }
}

#[css_module("/src/components/combobox/style.css")]
pub struct Styles;

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxProps<T: Clone + PartialEq + 'static = String> {
    #[props(default)]
    pub value: Option<ReadSignal<Option<T>>>,

    #[props(default)]
    pub default_value: Option<T>,

    #[props(default)]
    pub on_value_change: Callback<Option<T>>,

    #[props(default)]
    pub disabled: ReadSignal<bool>,

    #[props(default)]
    pub open: ReadSignal<Option<bool>>,

    #[props(default)]
    pub default_open: ReadSignal<bool>,

    #[props(default)]
    pub on_open_change: Callback<bool>,

    #[props(default)]
    pub query: ReadSignal<Option<String>>,

    #[props(default)]
    pub default_query: ReadSignal<String>,

    #[props(default)]
    pub on_query_change: Callback<String>,

    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,

    #[props(default = Callback::new(|(q, t): (String, String)| default_combobox_filter(&q, &t)))]
    pub filter: Callback<(String, String), bool>,

    #[props(default)]
    pub placeholder: ReadSignal<String>,

    #[props(default)]
    pub aria_label: Option<String>,

    #[props(default)]
    pub list_aria_label: Option<String>,

    #[props(default)]
    pub size: ComboboxSize,

    #[props(default)]
    pub variant: ComboboxVariant,

    #[props(default)]
    pub icon_position: IconPosition,

    #[props(default)]
    pub filter_position: FilterPosition,

    #[props(default)]
    pub scope_slot: Option<Element>,

    #[props(default)]
    pub shortcut_key: Option<String>,

    #[props(default)]
    pub invalid: bool,

    #[props(default)]
    pub loading: bool,

    #[props(default)]
    pub clearable: bool,

    #[props(default)]
    pub on_clear: Callback<()>,

    #[props(default)]
    pub full_width: bool,

    #[props(default)]
    pub leading_icon: Option<Element>,

    #[props(default)]
    pub tags: Option<Element>,

    #[props(default)]
    pub header: Option<Element>,

    #[props(default)]
    pub footer: Option<Element>,

    #[props(default)]
    pub helper_text: Option<String>,

    #[props(default)]
    pub error_message: Option<String>,

    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    pub children: Element,
}

#[component]
pub fn Combobox<T: Clone + PartialEq + 'static>(props: ComboboxProps<T>) -> Element {
    let base = attributes!(div {
        class: Styles::dx_combobox,
        "data-size": props.size.as_str(),
        "data-variant": props.variant.as_str(),
        "data-invalid": if props.invalid { "true" } else { "false" },
        "data-loading": if props.loading { "true" } else { "false" },
        "data-full-width": if props.full_width { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    let has_error = props.invalid && props.error_message.is_some();

    let render_icon = || {
        if let Some(icon) = props.leading_icon.clone() {
            rsx! { span { class: Styles::dx_combobox_leading_icon, aria_hidden: "true", {icon} } }
        } else {
            rsx! { span { class: Styles::dx_combobox_leading_icon, aria_hidden: "true", Search { size: "15px" } } }
        }
    };

    rsx! {
        div {
            class: Styles::dx_combobox_field,
            "data-full-width": if props.full_width { "true" } else { "false" },
            Combobox::Root {
                value: props.value,
                default_value: props.default_value,
                on_value_change: props.on_value_change,
                disabled: props.disabled,
                open: props.open,
                default_open: props.default_open,
                on_open_change: props.on_open_change,
                query: props.query,
                default_query: props.default_query,
                on_query_change: props.on_query_change,
                roving_loop: props.roving_loop,
                filter: props.filter,
                attributes: merged,
                div { class: Styles::dx_combobox_input_wrapper,
                    if props.filter_position == FilterPosition::Left {
                        if let Some(slot) = props.scope_slot.clone() {
                            div { class: Styles::dx_combobox_filter_slot, {slot} }
                        }
                    }
                    if props.icon_position == IconPosition::Left {
                        {render_icon()}
                    }
                    div { class: Styles::dx_combobox_input_area,
                        if let Some(tags) = props.tags {
                            div { class: Styles::dx_combobox_tags, {tags} }
                        }
                        Combobox::Input {
                            class: Styles::dx_combobox_input,
                            placeholder: props.placeholder,
                            aria_label: props.aria_label.clone(),
                        }
                    }
                    if props.clearable {
                        button {
                            r#type: "button",
                            class: Styles::dx_combobox_clear,
                            aria_label: "Clear selection",
                            onclick: move |_| props.on_clear.call(()),
                            X { size: "14px" }
                        }
                    }
                    if let Some(sc) = props.shortcut_key.clone() {
                        kbd { class: Styles::dx_combobox_shortcut, {sc} }
                    }
                    if props.icon_position == IconPosition::Right {
                        {render_icon()}
                    }
                    if props.filter_position == FilterPosition::Right {
                        if let Some(slot) = props.scope_slot.clone() {
                            div { class: Styles::dx_combobox_filter_slot, {slot} }
                        }
                    }
                    if props.loading {
                        span { class: Styles::dx_combobox_spinner, aria_hidden: "true" }
                    } else {
                        ChevronsUpDown {
                            class: Styles::dx_combobox_expand_icon,
                            size: "16px",
                        }
                    }
                }
                Combobox::Popup {
                    class: Styles::dx_combobox_list,
                    aria_label: props.list_aria_label.clone(),
                    if let Some(header) = props.header {
                        div { class: Styles::dx_combobox_popup_header, {header} }
                    }
                    div { class: Styles::dx_combobox_popup_body, {props.children} }
                    if let Some(footer) = props.footer {
                        div { class: Styles::dx_combobox_popup_footer, {footer} }
                    }
                }
            }
            if has_error {
                if let Some(err) = props.error_message {
                    p { class: Styles::dx_combobox_error, role: "alert", {err} }
                }
            } else if let Some(helper) = props.helper_text {
                p { class: Styles::dx_combobox_helper, {helper} }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxTagProps {
    pub label: String,
    #[props(default)]
    pub removable: bool,
    #[props(default)]
    pub on_remove: Callback<()>,
}

#[component]
pub fn ComboboxTag(props: ComboboxTagProps) -> Element {
    rsx! {
        span { class: Styles::dx_combobox_tag,
            span { {props.label} }
            if props.removable {
                button {
                    r#type: "button",
                    class: Styles::dx_combobox_tag_remove,
                    aria_label: "Remove tag",
                    onclick: move |evt| {
                        evt.stop_propagation();
                        props.on_remove.call(());
                    },
                    X { size: "12px" }
                }
            }
        }
    }
}

#[component]
pub fn ComboboxEmpty(props: Combobox::EmptyProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_combobox_empty
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Combobox::Empty {
            attributes: merged,
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct StyledComboboxOptionProps<T: Clone + PartialEq + 'static = String> {
    pub value: T,
    #[props(default)]
    pub text_value: ReadSignal<Option<String>>,
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    #[props(default)]
    pub id: ReadSignal<Option<String>>,
    pub index: ReadSignal<usize>,
    #[props(default)]
    pub aria_label: Option<String>,
    #[props(default)]
    pub aria_roledescription: Option<String>,
    #[props(default)]
    pub icon: Option<Element>,
    #[props(default)]
    pub subtitle_badge: Option<String>,
    #[props(default)]
    pub description: Option<String>,
    #[props(default)]
    pub badge: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn ComboboxOption<T: Clone + PartialEq + 'static>(
    props: StyledComboboxOptionProps<T>,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_combobox_option
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Combobox::Item::<T> {
            value: props.value,
            text_value: props.text_value,
            disabled: props.disabled,
            id: props.id,
            index: props.index,
            aria_label: props.aria_label,
            aria_roledescription: props.aria_roledescription,
            attributes: merged,
            if let Some(icon) = props.icon {
                span { class: Styles::dx_combobox_option_icon, aria_hidden: "true", {icon} }
            }
            span { class: Styles::dx_combobox_option_body,
                span { class: Styles::dx_combobox_option_label, {props.children} }
                if props.subtitle_badge.is_some() || props.description.is_some() {
                    span { class: Styles::dx_combobox_option_meta,
                        if let Some(pill) = props.subtitle_badge {
                            span { class: Styles::dx_combobox_option_pill, {pill} }
                        }
                        if let Some(desc) = props.description {
                            span { class: Styles::dx_combobox_option_desc, {desc} }
                        }
                    }
                }
            }
            if let Some(badge) = props.badge {
                span { class: Styles::dx_combobox_option_badge, {badge} }
            }
            Combobox::ItemIndicator {
                Check {
                    class: Styles::dx_combobox_check_icon,
                    size: "16px",
                }
            }
        }
    }
}

#[component]
pub fn ComboboxGroup(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_combobox_group, role: "group", {children} }
    }
}

#[component]
pub fn ComboboxGroupLabel(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_combobox_group_label, {children} }
    }
}

#[component]
pub fn ComboboxSeparator() -> Element {
    rsx! {
        div { class: Styles::dx_combobox_separator, role: "separator" }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxCreateOptionProps {
    pub label: String,
    #[props(default)]
    pub on_create: Callback<()>,
}

#[component]
pub fn ComboboxCreateOption(props: ComboboxCreateOptionProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: Styles::dx_combobox_create_option,
            onclick: move |_| props.on_create.call(()),
            Plus { size: "15px" }
            span { {props.label} }
        }
    }
}

#[component]
pub fn ComboboxFooter(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_combobox_footer, {children} }
    }
}

#[component]
pub fn ComboboxFooterRow(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_combobox_footer_row, {children} }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxActionButtonProps {
    #[props(default)]
    pub variant: ComboboxActionVariant,
    #[props(default)]
    pub full_width: bool,
    #[props(default)]
    pub disabled: bool,
    #[props(default)]
    pub leading_icon: Option<Element>,
    #[props(default)]
    pub trailing_icon: Option<Element>,
    #[props(default)]
    pub onclick: Callback<()>,
    pub children: Element,
}

#[component]
pub fn ComboboxActionButton(props: ComboboxActionButtonProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: Styles::dx_combobox_action_btn,
            "data-variant": props.variant.as_str(),
            "data-full-width": if props.full_width { "true" } else { "false" },
            disabled: props.disabled,
            onclick: move |_| props.onclick.call(()),
            if let Some(icon) = props.leading_icon {
                span { class: Styles::dx_combobox_action_icon, aria_hidden: "true", {icon} }
            }
            span { {props.children} }
            if let Some(icon) = props.trailing_icon {
                span { class: Styles::dx_combobox_action_icon, aria_hidden: "true", {icon} }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxScopeComboboxProps {
    pub scopes: Vec<String>,
    #[props(default)]
    pub value: Option<String>,
    #[props(default)]
    pub on_scope_change: Callback<String>,
    #[props(default)]
    pub position: FilterPosition,
    #[props(default)]
    pub style: ScopeStyle,
    #[props(default = true)]
    pub searchable: bool,
    #[props(default)]
    pub leading_icon: Option<Element>,
    #[props(default = "Filter scopes...".to_string())]
    pub search_placeholder: String,
    #[props(default = "Filter scope".to_string())]
    pub aria_label: String,
}

#[component]
pub fn ComboboxScopeCombobox(props: ComboboxScopeComboboxProps) -> Element {
    let mut open = use_signal(|| false);
    let mut query = use_signal(String::new);
    let mut highlighted = use_signal(|| None::<usize>);
    let mut internal_scope = use_signal(|| {
        props
            .value
            .clone()
            .or_else(|| props.scopes.first().cloned())
            .unwrap_or_else(|| "All Fields".to_string())
    });

    let active_scope = match props.value.clone() {
        Some(v) => v,
        None => internal_scope(),
    };
    let q_lower = query().trim().to_lowercase();
    let filtered: Vec<String> = props
        .scopes
        .iter()
        .filter(|item| q_lower.is_empty() || item.to_lowercase().contains(&q_lower))
        .cloned()
        .collect();
    let filtered_for_keys = filtered.clone();

    rsx! {
        div {
            class: Styles::dx_combobox_scope_cb,
            "data-filter-position": props.position.as_str(),
            "data-scope-style": props.style.as_str(),
            "data-state": if open() { "open" } else { "closed" },
            onkeydown: move |evt: KeyboardEvent| {
                match evt.key() {
                    Key::Named(NamedKey::Escape) if open() => {
                        open.set(false);
                        highlighted.set(None);
                        evt.prevent_default();
                        evt.stop_propagation();
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        if !open() {
                            open.set(true);
                            highlighted.set((!filtered_for_keys.is_empty()).then_some(0));
                        } else if !filtered_for_keys.is_empty() {
                            let len = filtered_for_keys.len();
                            let next = match highlighted() {
                                Some(idx) => (idx + 1) % len,
                                None => 0,
                            };
                            highlighted.set(Some(next));
                        }
                        evt.prevent_default();
                        evt.stop_propagation();
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        if open() && !filtered_for_keys.is_empty() {
                            let len = filtered_for_keys.len();
                            let prev = match highlighted() {
                                Some(0) | None => len - 1,
                                Some(idx) => idx - 1,
                            };
                            highlighted.set(Some(prev));
                            evt.prevent_default();
                            evt.stop_propagation();
                        }
                    }
                    Key::Named(NamedKey::Enter) if open() => {
                        if let Some(idx) = highlighted() {
                            if let Some(val) = filtered_for_keys.get(idx).cloned() {
                                internal_scope.set(val.clone());
                                props.on_scope_change.call(val);
                                open.set(false);
                                query.set(String::new());
                                highlighted.set(None);
                                evt.prevent_default();
                                evt.stop_propagation();
                            }
                        }
                    }
                    _ => {}
                }
            },
            button {
                r#type: "button",
                class: Styles::dx_combobox_scope_trigger,
                aria_haspopup: "listbox",
                aria_expanded: if open() { "true" } else { "false" },
                aria_label: props.aria_label,
                onclick: move |evt| {
                    evt.stop_propagation();
                    let next_open = !open();
                    open.set(next_open);
                    if !next_open {
                        highlighted.set(None);
                    }
                },
                if let Some(icon) = props.leading_icon.clone() {
                    span { class: Styles::dx_combobox_scope_icon, aria_hidden: "true", {icon} }
                } else {
                    span { class: Styles::dx_combobox_scope_icon, aria_hidden: "true",
                        SlidersHorizontal { size: "14px" }
                    }
                }
                span { class: Styles::dx_combobox_scope_label, {active_scope.clone()} }
                ChevronDown { class: Styles::dx_combobox_scope_chevron, size: "14px" }
            }
            if open() {
                div {
                    class: Styles::dx_combobox_scope_popup,
                    role: "listbox",
                    onclick: move |evt| evt.stop_propagation(),
                    if props.searchable {
                        input {
                            r#type: "search",
                            class: Styles::dx_combobox_scope_search,
                            value: "{query}",
                            placeholder: props.search_placeholder,
                            oninput: move |evt| {
                                query.set(evt.value());
                                highlighted.set(Some(0));
                            },
                        }
                    }
                    for (idx, item) in filtered.into_iter().enumerate() {
                        {
                            let is_sel = item == active_scope;
                            let is_hl = highlighted() == Some(idx);
                            let val_clone = item.clone();
                            rsx! {
                                button {
                                    key: "{item}",
                                    r#type: "button",
                                    role: "option",
                                    class: Styles::dx_combobox_scope_option,
                                    aria_selected: if is_sel { "true" } else { "false" },
                                    "data-selected": if is_sel { "true" } else { "false" },
                                    "data-highlighted": if is_hl { "true" } else { "false" },
                                    onclick: move |_| {
                                        internal_scope.set(val_clone.clone());
                                        props.on_scope_change.call(val_clone.clone());
                                        open.set(false);
                                        query.set(String::new());
                                        highlighted.set(None);
                                    },
                                    span { {item} }
                                    if is_sel {
                                        Check { size: "14px" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxScopePillsProps {
    pub scopes: Vec<String>,
    #[props(default)]
    pub active: Option<String>,
    #[props(default)]
    pub on_scope_change: Callback<String>,
}

#[component]
pub fn ComboboxScopePills(props: ComboboxScopePillsProps) -> Element {
    let current = props
        .active
        .clone()
        .or_else(|| props.scopes.first().cloned())
        .unwrap_or_default();
    let scopes_len = props.scopes.len();
    let scopes_for_nav = props.scopes.clone();

    rsx! {
        div { class: Styles::dx_combobox_scope_pills, role: "radiogroup",
            for (idx, scope) in props.scopes.into_iter().enumerate() {
                {
                    let is_active = scope == current;
                    let val = scope.clone();
                    let scopes_nav = scopes_for_nav.clone();
                    rsx! {
                        button {
                            key: "{scope}",
                            r#type: "button",
                            role: "radio",
                            tabindex: if is_active { "0" } else { "-1" },
                            class: Styles::dx_combobox_scope_pill_btn,
                            aria_checked: if is_active { "true" } else { "false" },
                            "data-active": if is_active { "true" } else { "false" },
                            onclick: move |_| props.on_scope_change.call(val.clone()),
                            onkeydown: move |evt: KeyboardEvent| {
                                if scopes_len == 0 {
                                    return;
                                }
                                let target_idx = match evt.key() {
                                    Key::Named(NamedKey::ArrowRight)
                                    | Key::Named(NamedKey::ArrowDown) => Some((idx + 1) % scopes_len),
                                    Key::Named(NamedKey::ArrowLeft)
                                    | Key::Named(NamedKey::ArrowUp) => {
                                        Some((idx + scopes_len - 1) % scopes_len)
                                    }
                                    Key::Named(NamedKey::Home) => Some(0),
                                    Key::Named(NamedKey::End) => Some(scopes_len - 1),
                                    _ => None,
                                };
                                if let Some(next_idx) = target_idx {
                                    if let Some(next_scope) = scopes_nav.get(next_idx) {
                                        props.on_scope_change.call(next_scope.clone());
                                    }
                                    evt.prevent_default();
                                    evt.stop_propagation();
                                }
                            },
                            {scope}
                        }
                    }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ComboboxScopeProps {
    pub scopes: Vec<String>,
    #[props(default)]
    pub value: Option<String>,
    #[props(default)]
    pub on_scope_change: Callback<String>,
    #[props(default)]
    pub position: FilterPosition,
    #[props(default = "Search scope".to_string())]
    pub aria_label: String,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
pub fn ComboboxScope(props: ComboboxScopeProps) -> Element {
    let base = attributes!(select {
        class: Styles::dx_combobox_scope,
        "data-filter-position": props.position.as_str(),
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        select {
            aria_label: props.aria_label,
            onchange: move |evt| props.on_scope_change.call(evt.value()),
            ..merged,
            for scope in props.scopes {
                option {
                    value: "{scope}",
                    selected: props.value.as_deref() == Some(scope.as_str()),
                    "{scope}"
                }
            }
        }
    }
}
