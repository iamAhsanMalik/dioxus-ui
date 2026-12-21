use dioxus::prelude::*;
use dioxus_components::badge::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};

#[component]
pub fn Demo() -> Element {
    let mut tags = use_signal(|| vec!["Rust", "Dioxus 0.8", "WASM", "Blitz Native"]);

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.1rem; align-items: flex-start;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;",
                Badge { variant: BadgeVariant::Success, surface: BadgeStyle::Soft, dot: true, pulse: true, "Live Production" }
                Badge { variant: BadgeVariant::Warning, surface: BadgeStyle::Soft, dot: true, "Building" }
                Badge { variant: BadgeVariant::Destructive, surface: BadgeStyle::Soft, dot: true, "Degraded" }
                Badge { variant: BadgeVariant::Primary, surface: BadgeStyle::Soft, VerifiedIcon {} "Verified" }
            }
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;",
                for tag in tags.read().clone() {
                    Badge {
                        key: "{tag}",
                        variant: BadgeVariant::Secondary,
                        surface: BadgeStyle::Outline,
                        removable: true,
                        on_remove: move |_| {
                            tags.write().retain(|t| *t != tag);
                        },
                        "{tag}"
                    }
                }
                if tags.read().is_empty() {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Xs,
                        onclick: move |_| tags.set(vec!["Rust", "Dioxus 0.8", "WASM", "Blitz Native"]),
                        "Restore Tags"
                    }
                }
            }
        }
    }
}
