use dioxus::prelude::*;
use dioxus_components::badge::{BadgeVariant, VerifiedIcon};
use dioxus_components::Badge;

#[component]
pub fn Demo() -> Element {
    let mut env = use_signal(|| "Production");

    let (version, status_text, status_variant) = match env() {
        "Staging" => ("v0.8.3-rc.1", "Pre-release", BadgeVariant::Secondary),
        "Canary" => ("v0.9.0-alpha", "Unstable", BadgeVariant::Destructive),
        _ => ("v0.8.2", "Stable", BadgeVariant::Primary),
    };

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.22rem 0.55rem; border-radius: 0.45rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.22rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                span { class: "text-sm font-semibold text-foreground", "Status & Release Badges" }
                div { style: "display: flex; gap: 0.3rem;",
                    for channel in ["Production", "Staging", "Canary"] {
                        button {
                            r#type: "button",
                            style: pill_style(env() == channel),
                            onclick: move |_| env.set(channel),
                            "{channel}"
                        }
                    }
                }
            }

            // Preserves all Playwright assertions: data-style primary/secondary/destructive/outline + Verified
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-3.5",
                style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 0.5rem;",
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

            // Live Package Card
            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3.5 py-2.5",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-xs font-semibold text-foreground", "dioxus-ui · {env}" }
                    span { class: "font-mono text-xs text-foreground-muted", "crates.io package" }
                }
                div { style: "display: flex; align-items: center; gap: 0.4rem;",
                    Badge::Root { variant: status_variant, "{status_text}" }
                    Badge::Root { variant: BadgeVariant::Outline, "{version}" }
                    Badge::Root { variant: BadgeVariant::Secondary, "MIT" }
                }
            }
        }
    }
}
