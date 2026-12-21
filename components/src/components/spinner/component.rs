use dioxus::prelude::*;
use dioxus_primitives::Spinner as SpinnerPrimitive;

#[css_module("/src/components/spinner/style.css")]
pub struct Styles;

/// Visual size presets for [`Spinner()`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpinnerSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl SpinnerSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Visual animation variant presets for [`Spinner()`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpinnerVariant {
    #[default]
    Ring,
    Dots,
    Bars,
}

impl SpinnerVariant {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ring => "ring",
            Self::Dots => "dots",
            Self::Bars => "bars",
        }
    }
}

/// Props for [`Spinner()`].
#[derive(Props, Clone, PartialEq)]
pub struct SpinnerProps {
    /// Accessible loading status label.
    #[props(default = "Loading".to_string())]
    pub label: String,

    /// Visual size preset.
    #[props(default)]
    pub size: SpinnerSize,

    /// Visual animation variant.
    #[props(default)]
    pub variant: SpinnerVariant,

    /// Additional HTML attributes applied to the spinner.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
pub fn Spinner(props: SpinnerProps) -> Element {
    rsx! {
        SpinnerPrimitive::Root {
            class: Styles::dx_spinner,
            label: props.label,
            "data-size": props.size.as_str(),
            "data-variant": props.variant.as_str(),
            attributes: props.attributes,
        }
    }
}
