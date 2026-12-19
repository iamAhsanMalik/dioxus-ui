use dioxus_components::number_field::{
    NumberField, NumberFieldDecrement, NumberFieldGroup, NumberFieldIncrement, NumberFieldInput,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        NumberField {
            default_value: Some(5.0),
            min: Some(0.0),
            max: Some(10.0),
            step: 1.0,
            NumberFieldGroup {
                NumberFieldDecrement { aria_label: "Decrease", "-" }
                NumberFieldInput { aria_label: "Quantity" }
                NumberFieldIncrement { aria_label: "Increase", "+" }
            }
        }
    }
}
