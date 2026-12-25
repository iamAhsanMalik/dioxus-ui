use dioxus::prelude::*;
use dioxus_components::RadioGroup;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| "blue".to_string());

    let (label, hex, token, desc) = match selected().as_str() {
        "red" => (
            "Red",
            "#dc2626",
            "--accent-crimson",
            "High-contrast alert & brand accent",
        ),
        "green" => (
            "Green",
            "#16a34a",
            "--accent-emerald",
            "Unavailable in this plan",
        ),
        _ => (
            "Blue",
            "#2563eb",
            "--accent-cobalt",
            "Default interactive surface accent",
        ),
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: baseline; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Accent Color" }
                    span { class: "text-xs text-foreground-subtle",
                        "Use Arrow keys to navigate. Disabled options are skipped automatically."
                    }
                }
                span { class: "font-mono text-xs font-semibold text-foreground", "{hex}" }
            }

            RadioGroup::Root {
                value: selected(),
                on_value_change: move |v| selected.set(v),
                RadioGroup::Item { value: "blue".to_string(), index: 0usize, "Blue" }
                RadioGroup::Item { value: "red".to_string(), index: 1usize, "Red" }
                RadioGroup::Item {
                    value: "green".to_string(),
                    index: 2usize,
                    disabled: true,
                    "Green"
                }
            }

            // Live Accent Theme Preview Card
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-3",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; align-items: center; gap: 0.65rem;",
                    span {
                        style: "width: 1.5rem; height: 1.5rem; border-radius: 9999px; background: {hex}; flex-shrink: 0; border: 2px solid rgba(255,255,255,0.2);",
                    }
                    div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                        span { class: "text-xs font-semibold text-foreground", "{label} · {token}" }
                        span { class: "text-xs text-foreground-muted", "{desc}" }
                    }
                }
                span {
                    style: "padding: 0.2rem 0.6rem; border-radius: 9999px; background: {hex}; color: #ffffff; font-size: 0.7rem; font-weight: 600; white-space: nowrap;",
                    "Active"
                }
            }
        }
    }
}
