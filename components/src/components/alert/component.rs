use dioxus::prelude::*;
use dioxus_primitives::Alert as AlertPrimitive;
pub use dioxus_primitives::Alert::AlertVariant;

#[css_module("/src/components/alert/style.css")]
pub struct Styles;

#[component]
pub fn Alert(props: AlertPrimitive::RootProps) -> Element {
    rsx! {
        AlertPrimitive::Root {
            class: Styles::dx_alert,
            variant: props.variant,
            role: props.role,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn AlertTitle(props: AlertPrimitive::TitleProps) -> Element {
    rsx! {
        AlertPrimitive::Title {
            class: Styles::dx_alert_title,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn AlertDescription(props: AlertPrimitive::DescriptionProps) -> Element {
    rsx! {
        AlertPrimitive::Description {
            class: Styles::dx_alert_description,
            attributes: props.attributes,
            {props.children}
        }
    }
}
