use dioxus::prelude::*;
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, Rating as RatingPrimitive,
};

#[css_module("/src/components/rating/style.css")]
pub struct Styles;

/// Size preset for [`Rating()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum RatingSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl RatingSize {
    fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Visual color variant for [`Rating()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum RatingVariant {
    #[default]
    Default,
    Warning,
    Danger,
    Success,
    Primary,
}

impl RatingVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Success => "success",
            Self::Primary => "primary",
        }
    }
}

/// Props for the styled [`Rating()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RatingProps {
    #[props(default = 5)]
    pub max: usize,
    #[props(default)]
    pub value: ReadSignal<Option<f64>>,
    #[props(default = 0.0)]
    pub default_value: f64,
    #[props(default)]
    pub on_value_change: Callback<f64>,
    #[props(default = 1.0)]
    pub step: f64,
    #[props(default)]
    pub allow_clear: bool,
    #[props(default)]
    pub read_only: ReadSignal<bool>,
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    #[props(default = "Rating".to_string())]
    pub aria_label: String,
    #[props(default)]
    pub size: RatingSize,
    #[props(default)]
    pub variant: RatingVariant,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn Rating(props: RatingProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_rating,
        "data-size": props.size.as_str(),
        "data-variant": props.variant.as_str(),
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        RatingPrimitive::Root {
            max: props.max,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            step: props.step,
            allow_clear: props.allow_clear,
            read_only: props.read_only,
            disabled: props.disabled,
            aria_label: props.aria_label,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn RatingItem(props: RatingPrimitive::ItemProps) -> Element {
    rsx! {
        RatingPrimitive::Item {
            class: Styles::dx_rating_item,
            value: props.value,
            attributes: props.attributes,
            children: props.children,
        }
    }
}
