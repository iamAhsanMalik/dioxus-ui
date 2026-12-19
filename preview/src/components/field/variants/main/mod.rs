use dioxus::prelude::*;
use dioxus_components::field::{Field, FieldControl, FieldDescription, FieldError, FieldLabel};

#[component]
pub fn Demo() -> Element {
    let mut email = use_signal(String::new);
    let is_invalid = move || !email.read().contains('@');

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            Field {
                invalid: is_invalid(),
                FieldLabel { "Work email" }
                FieldControl {
                    placeholder: "name@company.com",
                    value: email(),
                    on_value_change: move |v| email.set(v),
                }
                FieldDescription { "Used for workspace alerts and billing receipts." }
                if is_invalid() {
                    FieldError { "Please enter a valid work email." }
                }
            }
        }
    }
}
