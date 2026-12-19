use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use dioxus_primitives::Accordion;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/accordion/style.css")]
pub struct Styles;

#[component]
pub fn Accordion(props: Accordion::RootProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_accordion,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Accordion::Root {
            id: props.id,
            allow_multiple_open: props.allow_multiple_open,
            disabled: props.disabled,
            collapsible: props.collapsible,
            horizontal: props.horizontal,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn AccordionItem(props: Accordion::ItemProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_accordion_item,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Accordion::Item {
            disabled: props.disabled,
            default_open: props.default_open,
            on_change: props.on_change,
            on_trigger_click: props.on_trigger_click,
            index: props.index,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn AccordionTrigger(props: Accordion::TriggerProps) -> Element {
    let base = attributes!(button {
        class: Styles::dx_accordion_trigger,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Accordion::Trigger { id: props.id, attributes: merged,
            {props.children}
            ChevronDown {
                class: Styles::dx_accordion_expand_icon,
                size: "20px",
                stroke: "var(--secondary-color-4)",
            }
        }
    }
}

#[component]
pub fn AccordionContent(props: Accordion::PanelProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_accordion_content,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Accordion::Panel { id: props.id, attributes: merged,
            div { class: Styles::dx_accordion_content_inner, {props.children} }
        }
    }
}
