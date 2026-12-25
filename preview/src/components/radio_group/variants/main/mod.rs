use dioxus::prelude::*;
use dioxus_components::RadioGroup;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| "option1".to_string());

    let (tier_name, specs, price) = match selected().as_str() {
        "option2" => ("Performance", "8 vCPU · 16 GB RAM · NVMe", "$79/mo"),
        "option3" => ("Dedicated GPU", "A100 80 GB · Enterprise only", "Custom"),
        _ => ("Standard", "2 vCPU · 4 GB RAM · SSD", "$19/mo"),
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: baseline; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Compute Tier" }
                    span { class: "text-xs text-foreground-subtle",
                        "Use Arrow keys to navigate. Disabled tiers are skipped automatically."
                    }
                }
                span { class: "font-mono text-xs font-semibold text-foreground", "{price}" }
            }

            RadioGroup::Root {
                value: selected(),
                on_value_change: move |v| selected.set(v),
                RadioGroup::Item {
                    value: "option1".to_string(),
                    index: 0usize,
                    "Standard — 2 vCPU · $19/mo"
                }
                RadioGroup::Item {
                    value: "option2".to_string(),
                    index: 1usize,
                    "Performance — 8 vCPU · $79/mo"
                }
                RadioGroup::Item {
                    value: "option3".to_string(),
                    index: 2usize,
                    disabled: true,
                    "Dedicated GPU — Enterprise (Unavailable)"
                }
            }

            // Live Selected Summary
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-3",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-xs font-semibold text-foreground", "Selected: {tier_name}" }
                    span { class: "font-mono text-xs text-foreground-muted", "{specs}" }
                }
                span {
                    class: "font-mono text-xs text-foreground-subtle",
                    style: "padding: 0.15rem 0.5rem; border-radius: 9999px; border: 1px solid var(--border, #334155);",
                    "Ready"
                }
            }
        }
    }
}
