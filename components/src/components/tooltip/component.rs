use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::merge_attributes;
use dioxus_primitives::Tooltip;

#[css_module("/src/components/tooltip/style.css")]
pub struct Styles;

#[component]
pub fn Tooltip(props: Tooltip::RootProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_tooltip,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Tooltip::Root {
            disabled: props.disabled,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn TooltipTrigger(props: Tooltip::TriggerProps) -> Element {
    let base = attributes!(button {
        class: Styles::dx_tooltip_trigger,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Tooltip::Trigger {
            id: props.id,
            as: props.r#as,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn TooltipContent(props: Tooltip::PopupProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_tooltip_content,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Tooltip::Popup {
            id: props.id,
            side: props.side,
            align: props.align,
            attributes: merged,
            {props.children}
        }
    }
}
