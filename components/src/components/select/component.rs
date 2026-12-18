use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, ChevronDown};
use dioxus_primitives::Select;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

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

#[css_module("/src/components/select/style.css")]
pub struct Styles;

#[component]
pub fn Select<T: Clone + PartialEq + 'static>(props: Select::RootProps<T>) -> Element {
    let base = attributes!(div {
        class: Styles::dx_select
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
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
                Select::Value {}
                ChevronDown {
                    class: format!("{} dx-select-expand-icon", Styles::dx_select_expand_icon),
                    size: "20px",
                }
            }
            Select::Popup {
                class: Styles::dx_select_list,
                {props.children}
            }
        }
    }
}

#[component]
pub fn SelectMulti<T: Clone + PartialEq + 'static>(props: Select::MultiProps<T>) -> Element {
    let base = attributes!(div {
        class: Styles::dx_select
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Select::Multi {
            values: props.values,
            default_values: props.default_values,
            on_values_change: props.on_values_change,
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
                Select::Value {}
                ChevronDown {
                    class: format!("{} dx-select-expand-icon", Styles::dx_select_expand_icon),
                    size: "20px",
                }
            }
            Select::Popup {
                class: Styles::dx_select_list,
                {props.children}
            }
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

#[component]
pub fn SelectOption<T: Clone + PartialEq + 'static>(props: Select::ItemProps<T>) -> Element {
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
            {props.children}
            Select::ItemIndicator {
                Check {
                    class: Styles::dx_select_check_icon,
                    size: "1rem",
                }
            }
        }
    }
}
