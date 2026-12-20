use dioxus::prelude::*;
use dioxus_icons::lucide::{CircleAlert, Check};
use dioxus_primitives::Stepper as StepperPrimitive;
pub use dioxus_primitives::Stepper::{StepState, StepperOrientation};
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperVariant {
    #[default]
    Default,
    Outline,
    Minimal,
}

impl StepperVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Minimal => "minimal",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl StepperSize {
    fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

#[css_module("/src/components/stepper/style.css")]
pub struct Styles;

#[derive(Props, Clone, PartialEq)]
pub struct StyledStepperProps {
    #[props(default)]
    pub active_step: ReadSignal<Option<usize>>,
    #[props(default)]
    pub default_step: usize,
    #[props(default)]
    pub on_step_change: Callback<usize>,
    #[props(default)]
    pub linear: bool,
    #[props(default)]
    pub orientation: StepperOrientation,
    #[props(default)]
    pub variant: StepperVariant,
    #[props(default)]
    pub size: StepperSize,
    #[props(default = "Progress steps".to_string())]
    pub aria_label: String,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn Stepper(props: StyledStepperProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_stepper,
        "data-variant": props.variant.as_str(),
        "data-size": props.size.as_str(),
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        StepperPrimitive::Root {
            active_step: props.active_step,
            default_step: props.default_step,
            on_step_change: props.on_step_change,
            linear: props.linear,
            orientation: props.orientation,
            aria_label: props.aria_label,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn StepperItem(props: StepperPrimitive::ItemProps) -> Element {
    rsx! {
        StepperPrimitive::Item {
            class: Styles::dx_stepper_item,
            index: props.index,
            disabled: props.disabled,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn StepperTrigger(props: StepperPrimitive::TriggerProps) -> Element {
    rsx! {
        StepperPrimitive::Trigger {
            class: Styles::dx_stepper_trigger,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct StyledStepperIndicatorProps {
    #[props(default)]
    pub completed: bool,
    #[props(default)]
    pub error: bool,
    #[props(default)]
    pub loading: bool,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn StepperIndicator(props: StyledStepperIndicatorProps) -> Element {
    let base = attributes!(span {
        class: Styles::dx_stepper_indicator,
        "data-completed": if props.completed { "true" } else { "false" },
        "data-error": if props.error { "true" } else { "false" },
        "data-loading": if props.loading { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        StepperPrimitive::Indicator {
            attributes: merged,
            if props.loading {
                span { class: Styles::dx_stepper_spinner, aria_hidden: "true" }
            } else if props.error {
                CircleAlert { size: "16px" }
            } else if props.completed {
                Check { size: "16px" }
            } else {
                {props.children}
            }
        }
    }
}

#[component]
pub fn StepperTitle(props: StepperPrimitive::TitleProps) -> Element {
    rsx! {
        StepperPrimitive::Title {
            class: Styles::dx_stepper_title,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn StepperDescription(props: StepperPrimitive::DescriptionProps) -> Element {
    rsx! {
        StepperPrimitive::Description {
            class: Styles::dx_stepper_description,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn StepperSeparator(props: StepperPrimitive::SeparatorProps) -> Element {
    rsx! {
        StepperPrimitive::Separator {
            class: Styles::dx_stepper_separator,
            attributes: props.attributes,
        }
    }
}
