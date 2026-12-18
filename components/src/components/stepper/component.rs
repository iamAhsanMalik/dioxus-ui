use dioxus::prelude::*;
use dioxus_primitives::Stepper as StepperPrimitive;
pub use dioxus_primitives::Stepper::{StepState, StepperOrientation};

#[css_module("/src/components/stepper/style.css")]
pub struct Styles;

#[component]
pub fn Stepper(props: StepperPrimitive::RootProps) -> Element {
    rsx! {
        StepperPrimitive::Root {
            class: Styles::dx_stepper,
            active_step: props.active_step,
            default_step: props.default_step,
            on_step_change: props.on_step_change,
            linear: props.linear,
            orientation: props.orientation,
            aria_label: props.aria_label,
            attributes: props.attributes,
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

#[component]
pub fn StepperIndicator(props: StepperPrimitive::IndicatorProps) -> Element {
    rsx! {
        StepperPrimitive::Indicator {
            class: Styles::dx_stepper_indicator,
            attributes: props.attributes,
            {props.children}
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
