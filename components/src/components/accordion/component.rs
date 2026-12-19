use dioxus::prelude::*;
use dioxus_icons::lucide::ChevronDown;
use dioxus_primitives::Accordion;

#[css_module("/src/components/accordion/style.css")]
pub struct Styles;

#[component]
pub fn Accordion(props: Accordion::RootProps) -> Element {
    rsx! {
        Accordion::Root {
            class: Styles::dx_accordion,
            width: "15rem",
            id: props.id,
            allow_multiple_open: props.allow_multiple_open,
            disabled: props.disabled,
            collapsible: props.collapsible,
            horizontal: props.horizontal,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn AccordionItem(props: Accordion::ItemProps) -> Element {
    rsx! {
        Accordion::Item {
            class: Styles::dx_accordion_item,
            disabled: props.disabled,
            default_open: props.default_open,
            on_change: props.on_change,
            on_trigger_click: props.on_trigger_click,
            index: props.index,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn AccordionTrigger(props: Accordion::TriggerProps) -> Element {
    rsx! {
        Accordion::Trigger {
            class: Styles::dx_accordion_trigger,
            id: props.id,
            attributes: props.attributes,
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
    rsx! {
        Accordion::Panel {
            class: Styles::dx_accordion_content,
            id: props.id,
            attributes: props.attributes,
            div { class: Styles::dx_accordion_content_inner, {props.children} }
        }
    }
}
