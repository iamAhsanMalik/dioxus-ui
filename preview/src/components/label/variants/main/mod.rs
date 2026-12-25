use dioxus::prelude::*;
use dioxus_components::input::Input;
use dioxus_components::label::Label;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-2",
            Label { html_for: "name", "Name" }
            Input { id: "name", placeholder: "Enter your name" }
            span { class: "text-xs text-foreground-subtle",
                "Clicking the label moves focus directly to the associated input."
            }
        }
    }
}
