use dioxus_components::fieldset::{Fieldset, FieldsetLegend};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "width: 100%; max-width: 24rem;",
            Fieldset {
                FieldsetLegend { "Shipping Address" }
                p { "Enter your destination street and postal code." }
            }
        }
    }
}
