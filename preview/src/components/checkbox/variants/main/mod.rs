use dioxus::prelude::*;
use dioxus_components::checkbox::Checkbox;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm items-start gap-3",
            Checkbox { name: "tos-check", aria_label: "Demo Checkbox" }
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-medium leading-none text-foreground",
                    "Accept terms and conditions"
                }
                span { class: "text-xs text-foreground-muted",
                    "You agree to our Terms of Service and Privacy Policy."
                }
            }
        }
    }
}
