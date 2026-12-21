use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, ChevronDown, ChevronsUpDown, Search, X};
use dioxus_primitives::Select;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl SelectSize {
    fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectVariant {
    #[default]
    Default,
    Outline,
    Filled,
    Ghost,
}

impl SelectVariant {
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
pub enum SelectActionVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
    Destructive,
}

impl SelectActionVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
        }
    }
}

#[css_module("/src/components/select/style.css")]
pub struct Styles;

#[derive(Props, Clone, PartialEq)]
pub struct StyledSelectProps<T: Clone + PartialEq + 'static = String> {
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
    pub name: ReadSignal<String>,
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,
    #[props(default = ReadSignal::new(Signal::new(std::time::Duration::from_millis(1000))))]
    pub typeahead_timeout: ReadSignal<std::time::Duration>,
    #[props(default)]
    pub size: SelectSize,
    #[props(default)]
    pub variant: SelectVariant,
    #[props(default)]
    pub invalid: bool,
    #[props(default)]
    pub loading: bool,
    #[props(default)]
    pub full_width: bool,
    #[props(default)]
    pub chevron_double: bool,
    #[props(default)]
    pub placeholder: Option<String>,
    #[props(default)]
    pub leading_icon: Option<Element>,
    #[props(default)]
    pub trigger_content: Option<Element>,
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
pub fn Select<T: Clone + PartialEq + 'static>(props: StyledSelectProps<T>) -> Element {
    let base = attributes!(div {
        class: Styles::dx_select,
        "data-size": props.size.as_str(),
        "data-variant": props.variant.as_str(),
        "data-invalid": if props.invalid { "true" } else { "false" },
        "data-loading": if props.loading { "true" } else { "false" },
        "data-full-width": if props.full_width { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    let has_error = props.invalid && props.error_message.is_some();

    rsx! {
        div {
            class: Styles::dx_select_field,
            "data-full-width": if props.full_width { "true" } else { "false" },
            Select::Root {
                value: props.value,
                default_value: props.default_value,
                on_value_change: props.on_value_change,
                disabled: props.disabled,
                open: props.open,
                default_open: props.default_open,
                on_open_change: props.on_open_change,
                name: props.name,
                roving_loop: props.roving_loop,
                typeahead_timeout: props.typeahead_timeout,
                attributes: merged,
                Select::Trigger {
                    class: Styles::dx_select_trigger,
                    "aria-invalid": if props.invalid { Some("true") } else { None },
                    if let Some(custom) = props.trigger_content {
                        span { class: Styles::dx_select_value_wrap, {custom} }
                    } else {
                        if let Some(icon) = props.leading_icon.clone() {
                            span { class: Styles::dx_select_leading_icon, aria_hidden: "true", {icon} }
                        }
                        span { class: Styles::dx_select_value_wrap,
                            if let Some(ph) = props.placeholder.clone() {
                                Select::Value { placeholder: ph }
                            } else {
                                Select::Value {}
                            }
                        }
                    }
                    if props.loading {
                        span { class: Styles::dx_select_spinner, aria_hidden: "true" }
                    } else if props.chevron_double {
                        ChevronsUpDown {
                            class: Styles::dx_select_expand_icon,
                            size: "16px",
                        }
                    } else {
                        ChevronDown {
                            class: format!("{} dx-select-expand-icon", Styles::dx_select_expand_icon),
                            size: "16px",
                        }
                    }
                }
                Select::Popup {
                    class: Styles::dx_select_list,
                    if let Some(header) = props.header {
                        div { class: Styles::dx_select_popup_header, {header} }
                    }
                    div { class: Styles::dx_select_popup_body, {props.children} }
                    if let Some(footer) = props.footer {
                        div { class: Styles::dx_select_popup_footer, {footer} }
                    }
                }
            }
            if has_error {
                if let Some(err) = props.error_message {
                    p { class: Styles::dx_select_error, role: "alert", {err} }
                }
            } else if let Some(helper) = props.helper_text {
                p { class: Styles::dx_select_helper, {helper} }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct StyledSelectMultiProps<T: Clone + PartialEq + 'static = String> {
    #[props(default)]
    pub values: ReadSignal<Option<Vec<T>>>,
    #[props(default)]
    pub default_values: Vec<T>,
    #[props(default)]
    pub on_values_change: Callback<Vec<T>>,
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,
    #[props(default)]
    pub default_open: ReadSignal<bool>,
    #[props(default)]
    pub on_open_change: Callback<bool>,
    #[props(default)]
    pub name: ReadSignal<String>,
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,
    #[props(default = ReadSignal::new(Signal::new(std::time::Duration::from_millis(1000))))]
    pub typeahead_timeout: ReadSignal<std::time::Duration>,
    #[props(default)]
    pub size: SelectSize,
    #[props(default)]
    pub variant: SelectVariant,
    #[props(default)]
    pub invalid: bool,
    #[props(default)]
    pub loading: bool,
    #[props(default)]
    pub full_width: bool,
    #[props(default)]
    pub clearable: bool,
    #[props(default)]
    pub on_clear: Callback<()>,
    #[props(default)]
    pub placeholder: Option<String>,
    #[props(default)]
    pub leading_icon: Option<Element>,
    #[props(default)]
    pub trigger_content: Option<Element>,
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
pub fn SelectMulti<T: Clone + PartialEq + 'static>(props: StyledSelectMultiProps<T>) -> Element {
    let base = attributes!(div {
        class: Styles::dx_select,
        "data-size": props.size.as_str(),
        "data-variant": props.variant.as_str(),
        "data-invalid": if props.invalid { "true" } else { "false" },
        "data-loading": if props.loading { "true" } else { "false" },
        "data-full-width": if props.full_width { "true" } else { "false" },
        "data-multiple": "true",
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    let has_error = props.invalid && props.error_message.is_some();

    let mut has_uncontrolled_value = use_signal(|| !props.default_values.is_empty());
    let has_value = match props.values.read().as_ref() {
        Some(v) => !v.is_empty(),
        None => has_uncontrolled_value(),
    };
    let user_on_values_change = props.on_values_change;
    let on_values_change = Callback::new(move |next: Vec<T>| {
        has_uncontrolled_value.set(!next.is_empty());
        user_on_values_change.call(next);
    });

    rsx! {
        div {
            class: Styles::dx_select_field,
            "data-full-width": if props.full_width { "true" } else { "false" },
            Select::Multi {
                values: props.values,
                default_values: props.default_values,
                on_values_change,
                disabled: props.disabled,
                open: props.open,
                default_open: props.default_open,
                on_open_change: props.on_open_change,
                name: props.name,
                roving_loop: props.roving_loop,
                typeahead_timeout: props.typeahead_timeout,
                attributes: merged,
                div {
                    style: "display: flex; align-items: center; width: 100%;",
                    Select::Trigger {
                        class: Styles::dx_select_trigger,
                        "aria-invalid": if props.invalid { Some("true") } else { None },
                        if let Some(custom) = props.trigger_content {
                            span { class: Styles::dx_select_value_wrap, {custom} }
                        } else {
                            if let Some(icon) = props.leading_icon.clone() {
                                span { class: Styles::dx_select_leading_icon, aria_hidden: "true", {icon} }
                            }
                            span { class: Styles::dx_select_value_wrap,
                                if let Some(ph) = props.placeholder.clone() {
                                    Select::Value { placeholder: ph }
                                } else {
                                    Select::Value {}
                                }
                            }
                        }
                        if props.loading {
                            span { class: Styles::dx_select_spinner, aria_hidden: "true" }
                        } else {
                            ChevronDown {
                                class: format!("{} dx-select-expand-icon", Styles::dx_select_expand_icon),
                                size: "16px",
                            }
                        }
                    }
                    if props.clearable && has_value {
                        button {
                            r#type: "button",
                            class: Styles::dx_select_clear,
                            aria_label: "Clear selection",
                            onclick: move |evt| {
                                evt.stop_propagation();
                                has_uncontrolled_value.set(false);
                                props.on_clear.call(());
                            },
                            X { size: "14px" }
                        }
                    }
                }
                Select::Popup {
                    class: Styles::dx_select_list,
                    if let Some(header) = props.header {
                        div { class: Styles::dx_select_popup_header, {header} }
                    }
                    div { class: Styles::dx_select_popup_body, {props.children} }
                    if let Some(footer) = props.footer {
                        div { class: Styles::dx_select_popup_footer, {footer} }
                    }
                }
            }
            if has_error {
                if let Some(err) = props.error_message {
                    p { class: Styles::dx_select_error, role: "alert", {err} }
                }
            } else if let Some(helper) = props.helper_text {
                p { class: Styles::dx_select_helper, {helper} }
            }
        }
    }
}

#[component]
pub fn SelectGroup(props: Select::GroupProps) -> Element {
    rsx! {
        Select::Group {
            id: props.id,
            disabled: props.disabled,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn SelectGroupLabel(props: Select::GroupLabelProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_select_group_label
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Select::GroupLabel {
            id: props.id,
            attributes: merged,
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct StyledSelectOptionProps<T: Clone + PartialEq + 'static = String> {
    #[props(into)]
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
    pub description: Option<String>,
    #[props(default)]
    pub subtitle_badge: Option<String>,
    #[props(default)]
    pub badge: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn SelectOption<T: Clone + PartialEq + 'static>(props: StyledSelectOptionProps<T>) -> Element {
    let base = attributes!(div {
        class: Styles::dx_select_option
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Select::Item::<T> {
            value: props.value,
            text_value: props.text_value,
            disabled: props.disabled,
            id: props.id,
            index: props.index,
            aria_label: props.aria_label,
            aria_roledescription: props.aria_roledescription,
            attributes: merged,
            if let Some(icon) = props.icon {
                span { class: Styles::dx_select_option_icon, aria_hidden: "true", {icon} }
            }
            span { class: Styles::dx_select_option_body,
                span { class: Styles::dx_select_option_label, {props.children} }
                if props.subtitle_badge.is_some() || props.description.is_some() {
                    span { class: Styles::dx_select_option_meta,
                        if let Some(pill) = props.subtitle_badge {
                            span { class: Styles::dx_select_option_pill, {pill} }
                        }
                        if let Some(desc) = props.description {
                            span { class: Styles::dx_select_option_desc, {desc} }
                        }
                    }
                }
            }
            if let Some(badge) = props.badge {
                span { class: Styles::dx_select_option_badge, {badge} }
            }
            Select::ItemIndicator {
                Check {
                    class: Styles::dx_select_check_icon,
                    size: "1rem",
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct SelectSearchInputProps {
    #[props(default)]
    pub value: String,
    #[props(default = "Filter options...".to_string())]
    pub placeholder: String,
    #[props(default)]
    pub on_input: Callback<String>,
}

#[component]
pub fn SelectSearchInput(props: SelectSearchInputProps) -> Element {
    rsx! {
        div { class: Styles::dx_select_search_wrap,
            Search { class: Styles::dx_select_search_icon, size: "15px" }
            input {
                r#type: "search",
                class: Styles::dx_select_search_input,
                value: props.value,
                placeholder: props.placeholder,
                oninput: move |evt| props.on_input.call(evt.value()),
                onkeydown: move |evt: KeyboardEvent| {
                    if evt.key() != Key::Named(NamedKey::Escape) {
                        evt.stop_propagation();
                    }
                },
            }
        }
    }
}

#[component]
pub fn SelectFooter(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_select_footer, {children} }
    }
}

#[component]
pub fn SelectFooterRow(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_select_footer_row, {children} }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct SelectActionButtonProps {
    #[props(default)]
    pub variant: SelectActionVariant,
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
pub fn SelectActionButton(props: SelectActionButtonProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: Styles::dx_select_action_btn,
            "data-variant": props.variant.as_str(),
            "data-full-width": if props.full_width { "true" } else { "false" },
            disabled: props.disabled,
            onclick: move |_| props.onclick.call(()),
            if let Some(icon) = props.leading_icon {
                span { class: Styles::dx_select_action_icon, aria_hidden: "true", {icon} }
            }
            span { {props.children} }
            if let Some(icon) = props.trailing_icon {
                span { class: Styles::dx_select_action_icon, aria_hidden: "true", {icon} }
            }
        }
    }
}

#[component]
pub fn SelectSeparator() -> Element {
    rsx! {
        div { class: Styles::dx_select_separator, role: "separator" }
    }
}
