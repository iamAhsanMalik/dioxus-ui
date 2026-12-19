use dioxus::prelude::*;
use dioxus_components::number_field::{
    NumberField, NumberFieldDecrement, NumberFieldGroup, NumberFieldIncrement, NumberFieldInput,
};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-semibold text-foreground", "Team seats" }
                span { class: "text-xs text-foreground-subtle",
                    "Between 0 and 10 seats. Use +/- or Arrow keys."
                }
            }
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
}
