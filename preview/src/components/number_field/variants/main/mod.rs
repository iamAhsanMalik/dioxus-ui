use dioxus::prelude::*;
use dioxus_components::NumberField;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            span { class: "text-sm font-medium text-foreground", "Team seats" }
            NumberField::Root {
                default_value: Some(5.0),
                min: Some(0.0),
                max: Some(10.0),
                step: 1.0,
                NumberField::Group {
                    NumberField::Decrement { aria_label: "Decrease", "-" }
                    NumberField::Input { aria_label: "Quantity" }
                    NumberField::Increment { aria_label: "Increase", "+" }
                }
            }
            span { class: "text-xs text-foreground-muted",
                "Between 0 and 10 seats. Use +/- or Arrow keys."
            }
        }
    }
}
