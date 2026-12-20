use dioxus::prelude::*;
use dioxus_icons::lucide::{CircleAlert, CircleCheck, Info, TriangleAlert, X};
use dioxus_primitives::Alert as AlertPrimitive;
pub use dioxus_primitives::Alert::AlertVariant;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertAppearance {
    #[default]
    Soft,
    Outline,
    Solid,
    LeftAccent,
}

impl AlertAppearance {
    fn as_str(self) -> &'static str {
        match self {
            Self::Soft => "soft",
            Self::Outline => "outline",
            Self::Solid => "solid",
            Self::LeftAccent => "left-accent",
        }
    }
}

#[css_module("/src/components/alert/style.css")]
pub struct Styles;

#[derive(Props, Clone, PartialEq)]
pub struct StyledAlertProps {
    #[props(default)]
    pub variant: AlertVariant,
    #[props(default)]
    pub appearance: AlertAppearance,
    #[props(default)]
    pub role: Option<&'static str>,
    #[props(default = true)]
    pub show_icon: bool,
    #[props(default)]
    pub icon: Option<Element>,
    #[props(default)]
    pub compact: bool,
    #[props(default)]
    pub dismissible: bool,
    #[props(default)]
    pub on_dismiss: Callback<()>,
    #[props(default)]
    pub actions: Option<Element>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn Alert(props: StyledAlertProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_alert,
        "data-appearance": props.appearance.as_str(),
        "data-compact": if props.compact { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    let default_icon = match props.variant {
        AlertVariant::Success => rsx! { CircleCheck { size: "18px" } },
        AlertVariant::Warning => rsx! { TriangleAlert { size: "18px" } },
        AlertVariant::Destructive => rsx! { CircleAlert { size: "18px" } },
        AlertVariant::Info | AlertVariant::Default => rsx! { Info { size: "18px" } },
    };

    rsx! {
        AlertPrimitive::Root {
            variant: props.variant,
            role: props.role,
            attributes: merged,
            if props.show_icon {
                span { class: Styles::dx_alert_icon, aria_hidden: "true",
                    if let Some(custom) = props.icon {
                        {custom}
                    } else {
                        {default_icon}
                    }
                }
            }
            div { class: Styles::dx_alert_body,
                {props.children}
                if let Some(actions) = props.actions {
                    div { class: Styles::dx_alert_actions, {actions} }
                }
            }
            if props.dismissible {
                button {
                    r#type: "button",
                    class: Styles::dx_alert_close,
                    aria_label: "Dismiss alert",
                    onclick: move |_| props.on_dismiss.call(()),
                    X { size: "16px" }
                }
            }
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

#[component]
pub fn AlertActions(children: Element) -> Element {
    rsx! {
        div { class: Styles::dx_alert_actions, {children} }
    }
}
