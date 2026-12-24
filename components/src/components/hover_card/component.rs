use dioxus::prelude::*;
use dioxus_primitives::HoverCard;
#[css_module("/src/components/hover_card/style.css")]
pub struct Styles;

#[component]
pub fn HoverCard(props: HoverCard::RootProps) -> Element {
    rsx! {
        HoverCard::Root {
            class: Styles::dx_hover_card,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            disabled: props.disabled,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn HoverCardTrigger(props: HoverCard::TriggerProps) -> Element {
    rsx! {
        HoverCard::Trigger {
            class: Styles::dx_hover_card_trigger,
            id: props.id,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn HoverCardContent(props: HoverCard::PopupProps) -> Element {
    rsx! {
        HoverCard::Popup {
            class: Styles::dx_hover_card_content,
            side: props.side,
            align: props.align,
            id: props.id,
            force_mount: props.force_mount,
            close_on_escape: props.close_on_escape,
            attributes: props.attributes,
            {props.children}
        }
    }
}
