use dioxus::prelude::*;
use dioxus_components::Fieldset;
use dioxus_components::fieldset::Fieldset;
use dioxus_components::input::Input;
use dioxus_components::label::Label;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-md",
            Fieldset::Root {
                Fieldset::Legend { "Shipping Address" }
                div { class: "mt-2 grid grid-cols-1 gap-3 sm:grid-cols-2",
                    div { class: "flex flex-col gap-1.5 sm:col-span-2",
                        Label { html_for: "fs-street", "Street" }
                        Input { id: "fs-street", placeholder: "42 Jalan Damansara" }
                    }
                    div { class: "flex flex-col gap-1.5",
                        Label { html_for: "fs-city", "City" }
                        Input { id: "fs-city", placeholder: "Petaling Jaya" }
                    }
                    div { class: "flex flex-col gap-1.5",
                        Label { html_for: "fs-postal", "Postal code" }
                        Input { id: "fs-postal", placeholder: "47800" }
                    }
                }
            }
        }
    }
}
