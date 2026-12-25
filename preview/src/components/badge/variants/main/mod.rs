use dioxus::prelude::*;
use dioxus_components::Badge;
use dioxus_components::badge::{BadgeVariant, VerifiedIcon};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-md flex-col items-center gap-4",
            span { class: "text-xs font-medium text-foreground-muted", "Status & Release Badges" }
            div { class: "flex flex-wrap items-center justify-center gap-2",
                Badge::Root { "Primary" }
                Badge::Root { variant: BadgeVariant::Secondary, "Secondary" }
                Badge::Root { variant: BadgeVariant::Destructive, "Destructive" }
                Badge::Root { variant: BadgeVariant::Outline, "Outline" }
                Badge::Root {
                    variant: BadgeVariant::Secondary,
                    style: "background-color: var(--focused-border-color)",
                    VerifiedIcon {}
                    "Verified"
                }
            }
            div { class: "flex w-full items-center justify-between rounded-lg border border-border bg-surface-subtle px-3.5 py-2.5",
                div { class: "flex flex-col",
                    span { class: "text-xs font-medium text-foreground", "dioxus-ui" }
                    span { class: "text-[11px] text-foreground-muted", "crates.io package" }
                }
                div { class: "flex items-center gap-1.5",
                    Badge::Root { variant: BadgeVariant::Outline, "v0.8.2" }
                    Badge::Root { variant: BadgeVariant::Secondary, "MIT" }
                }
            }
        }
    }
}
