use dioxus::prelude::*;
use dioxus_icons::lucide::{Search, X};
pub use dioxus_primitives::SearchField::{FilterPosition, IconPosition, ScopeStyle};
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, SearchField as Primitive,
};

#[css_module("/src/components/search_field/style.css")]
pub struct Styles;

/// Visual variants for [`SearchField`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum SearchFieldVariant {
    #[default]
    Default,
    Outline,
    Filled,
    Ghost,
}

impl SearchFieldVariant {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Filled => "filled",
            Self::Ghost => "ghost",
        }
    }
}

/// Size presets for [`SearchField`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum SearchFieldSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl SearchFieldSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

#[component]
pub fn SearchField(
    #[props(default)] variant: SearchFieldVariant,
    #[props(default)] size: SearchFieldSize,
    #[props(default)] id: ReadSignal<Option<String>>,
    #[props(default)] value: ReadSignal<Option<String>>,
    #[props(default)] default_value: String,
    #[props(default)] on_value_change: Callback<String>,
    #[props(default)] open: ReadSignal<Option<bool>>,
    #[props(default = false)] default_open: bool,
    #[props(default)] on_open_change: Callback<bool>,
    #[props(default)] scope: ReadSignal<Option<Option<String>>>,
    #[props(default)] default_scope: Option<String>,
    #[props(default)] on_scope_change: Callback<Option<String>>,
    #[props(default)] loading: ReadSignal<bool>,
    #[props(default)] disabled: ReadSignal<bool>,
    #[props(default = true)] open_on_focus: bool,
    #[props(default = true)] auto_filter: bool,
    #[props(default)] shortcut_key: Option<&'static str>,
    #[props(default)] on_submit: Callback<String>,
    #[props(default)] on_select: Callback<String>,
    #[props(default)] on_clear: Callback<()>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_search_field,
        "data-variant": variant.as_str(),
        "data-size": size.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        Primitive::Root {
            id,
            value,
            default_value,
            on_value_change,
            open,
            default_open,
            on_open_change,
            scope,
            default_scope,
            on_scope_change,
            loading,
            disabled,
            open_on_focus,
            auto_filter,
            shortcut_key,
            on_submit,
            on_select,
            on_clear,
            attributes: merged,
            {children}
        }
    }
}

#[component]
pub fn SearchFieldControl(
    #[props(default = true)] show_icon: bool,
    #[props(default)] icon_position: IconPosition,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let effective_pos = if !show_icon {
        IconPosition::None
    } else {
        icon_position
    };
    let base = attributes!(div {
        class: Styles::dx_search_control,
        "data-icon-position": effective_pos.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        Primitive::Control {
            attributes: merged,
            if effective_pos == IconPosition::Left {
                span { class: Styles::dx_search_icon, aria_hidden: "true",
                    Search { size: "15px" }
                }
            }
            {children}
            if effective_pos == IconPosition::Right {
                span { class: Styles::dx_search_icon, aria_hidden: "true",
                    Search { size: "15px" }
                }
            }
        }
    }
}

#[component]
pub fn SearchFieldScope(
    scopes: Vec<String>,
    #[props(default)] position: FilterPosition,
    #[props(default = "Search scope".to_string())] aria_label: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(select {
        class: Styles::dx_search_scope,
        "data-filter-position": position.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        Primitive::Scope {
            scopes,
            aria_label,
            attributes: merged,
        }
    }
}

#[component]
pub fn SearchFieldScopeCombobox(props: Primitive::ScopeComboboxProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_search_scope_cb,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::ScopeCombobox {
            scopes: props.scopes,
            position: props.position,
            style: props.style,
            searchable: props.searchable,
            leading_icon: props.leading_icon,
            search_placeholder: props.search_placeholder,
            aria_label: props.aria_label,
            attributes: merged,
        }
    }
}

#[component]
pub fn SearchFieldShortcut(props: Primitive::ShortcutProps) -> Element {
    let base = attributes!(kbd {
        class: Styles::dx_search_shortcut,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Shortcut {
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn SearchFieldInput(props: Primitive::InputProps) -> Element {
    let base = attributes!(input {
        class: Styles::dx_search_input,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Input {
            placeholder: props.placeholder,
            attributes: merged,
        }
    }
}

#[component]
pub fn SearchFieldClear(props: Primitive::ClearProps) -> Element {
    let base = attributes!(button {
        class: Styles::dx_search_clear,
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    let children = props
        .children
        .unwrap_or_else(|| rsx! { X { size: "14px" } });

    rsx! {
        Primitive::Clear {
            attributes: merged,
            {children}
        }
    }
}

#[component]
pub fn SearchFieldSpinner(props: Primitive::SpinnerProps) -> Element {
    let base = attributes!(span {
        class: Styles::dx_search_spinner,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Spinner {
            attributes: merged,
            children: props.children,
        }
    }
}

#[component]
pub fn SearchFieldDropdown(props: Primitive::DropdownProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_search_dropdown,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Dropdown {
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn SearchFieldGroup(props: Primitive::GroupProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_search_group,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Group {
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn SearchFieldGroupLabel(props: Primitive::GroupLabelProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_search_group_label,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::GroupLabel {
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn SearchFieldOption(props: Primitive::OptionProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_search_option,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Option {
            value: props.value,
            keywords: props.keywords,
            disabled: props.disabled,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn SearchFieldEmpty(props: Primitive::EmptyProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_search_empty,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Primitive::Empty {
            attributes: merged,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::input::{Input, InputSize, InputVariant};

    #[test]
    fn styled_search_field_combobox_scope_positions_and_input_render_via_ssr() {
        #[component]
        fn App() -> Element {
            rsx! {
                SearchField {
                    variant: SearchFieldVariant::Filled,
                    size: SearchFieldSize::Lg,
                    default_value: "dune".to_string(),
                    default_open: true,
                    loading: true,
                    SearchFieldControl {
                        icon_position: IconPosition::Right,
                        SearchFieldInput { placeholder: "Search media..." }
                        SearchFieldScopeCombobox {
                            position: FilterPosition::Right,
                            scopes: vec!["All".into(), "Movies".into(), "Audio".into()],
                        }
                        SearchFieldSpinner {}
                        SearchFieldClear {}
                    }
                    SearchFieldDropdown {
                        SearchFieldGroup {
                            SearchFieldGroupLabel { "Library" }
                            SearchFieldOption { value: "Dune Part Two.mkv".to_string(), "Dune Part Two.mkv" }
                        }
                    }
                }
                Input {
                    variant: InputVariant::Outline,
                    size: InputSize::Sm,
                    invalid: true,
                    placeholder: "Stream URL",
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"data-icon-position="right""#));
        assert!(html.contains(r#"data-filter-position="right""#));
        assert!(html.contains(r#"data-search-scope-combobox="true""#));
        assert!(html.contains("Dune Part Two.mkv"));
        assert!(html.contains(r#"aria-invalid="true""#));
    }
}
