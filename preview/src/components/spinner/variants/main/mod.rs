use dioxus::prelude::*;
use dioxus_components::spinner::{Spinner, SpinnerSize};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center justify-center gap-8",
            div { class: "flex flex-col items-center gap-2",
                Spinner { size: SpinnerSize::Sm, label: "Loading small" }
                span { class: "text-xs text-foreground-muted", "Small" }
            }
            div { class: "flex flex-col items-center gap-2",
                Spinner { size: SpinnerSize::Md, label: "Syncing workspace" }
                span { class: "text-xs text-foreground-muted", "Medium" }
            }
            div { class: "flex flex-col items-center gap-2",
                Spinner { size: SpinnerSize::Lg, label: "Loading large" }
                span { class: "text-xs text-foreground-muted", "Large" }
            }
        }
    }
}
