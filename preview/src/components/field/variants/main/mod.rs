use dioxus::prelude::*;
use dioxus_components::Field;

#[component]
pub fn Demo() -> Element {
    let mut email = use_signal(String::new);
    let is_invalid = move || !email.read().contains('@');

    rsx! {
        div { class: "w-full max-w-sm",
            Field::Root {
                invalid: is_invalid(),
                Field::Label { "Work email" }
                Field::Control {
                    placeholder: "name@company.com",
                    value: email(),
                    on_value_change: move |v| email.set(v),
                }
                Field::Description { "Used for workspace alerts and billing receipts." }
                div { class: "min-h-5",
                    if is_invalid() {
                        Field::Error { "Please enter a valid work email." }
                    }
                }
            }
        }
    }
}
