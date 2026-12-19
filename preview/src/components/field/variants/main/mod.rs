use dioxus_components::field::{
    Field, FieldControl, FieldDescription, FieldError, FieldLabel,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "width: 100%; max-width: 22rem;",
            Field {
                invalid: true,
                FieldLabel { "Work email" }
                FieldControl { placeholder: "name@company.com" }
                FieldDescription { "Used for workspace alerts." }
                FieldError { "Please enter a valid work email." }
            }
        }
    }
}
