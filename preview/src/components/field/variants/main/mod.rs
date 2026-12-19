use dioxus::prelude::*;
use dioxus_components::Field;
use dioxus_components::field::Field;

#[component]
pub fn Demo() -> Element {
    let mut email = use_signal(String::new);
    let is_invalid = move || !email.read().contains('@');

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            Field::Root {
                invalid: is_invalid(),
                Field::Label { "Work email" }
                Field::Control {
                    placeholder: "name@company.com",
                    value: email(),
                    on_value_change: move |v| email.set(v),
                }
                Field::Description { "Used for workspace alerts and billing receipts." }
                if is_invalid() {
                    Field::Error { "Please enter a valid work email." }
                }
            }
        }
    }
}
