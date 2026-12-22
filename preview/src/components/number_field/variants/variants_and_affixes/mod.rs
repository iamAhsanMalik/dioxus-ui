use dioxus::prelude::*;
use dioxus_components::number_field::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 24rem;",
            NumberField { default_value: Some(29.0), min: Some(0.0), max: Some(500.0), variant: NumberFieldVariant::Outline, stepper_layout: NumberFieldStepperLayout::Split, full_width: true,
                NumberFieldGroup { prefix: Some("$".to_string()), suffix: Some("USD".to_string()),
                    NumberFieldDecrement { aria_label: "Decrease amount", "-" }
                    NumberFieldInput { placeholder: Some("Amount".to_string()), aria_label: "Amount in USD" }
                    NumberFieldIncrement { aria_label: "Increase amount", "+" }
                }
            }
            NumberField { default_value: Some(12.0), variant: NumberFieldVariant::Filled, size: NumberFieldSize::Sm, stepper_layout: NumberFieldStepperLayout::Stacked, full_width: true,
                NumberFieldGroup { suffix: Some("px".to_string()),
                    NumberFieldInput { aria_label: "Spacing in pixels" }
                    NumberFieldIncrement { aria_label: "Increase spacing", "+" }
                    NumberFieldDecrement { aria_label: "Decrease spacing", "-" }
                }
            }
        }
    }
}
