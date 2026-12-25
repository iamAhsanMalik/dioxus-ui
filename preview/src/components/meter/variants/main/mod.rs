use dioxus::prelude::*;
use dioxus_components::Meter;

#[component]
pub fn Demo() -> Element {
    let mut usage = use_signal(|| 72.0f64);
    let current = usage();

    let (status_label, status_color) = if current >= 85.0 {
        ("Critical", "#ef4444")
    } else if current >= 65.0 {
        ("Elevated", "#f59e0b")
    } else {
        ("Healthy", "#10b981")
    };

    let db_gb = (current * 0.55) as u32;
    let assets_gb = (current * 0.30) as u32;
    let logs_gb = (current as u32).saturating_sub(db_gb + assets_gb);

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.25rem 0.55rem; border-radius: 0.45rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.25rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Cluster Storage Quota" }
                    span { class: "text-xs text-foreground-subtle",
                        "Semantic meter with live threshold status."
                    }
                }
                span {
                    style: "padding: 0.18rem 0.55rem; border-radius: 9999px; background: {status_color}; color: #ffffff; font-size: 0.68rem; font-weight: 600;",
                    "{status_label}"
                }
            }

            // Preserves single role="meter" with initial aria-valuenow="72", min="0", max="100"
            Meter::Root { value: current, min: 0.0, max: 100.0,
                Meter::Label { "Storage Used" }
                Meter::Value {}
                Meter::Track { Meter::Indicator {} }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle p-3",
                style: "display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-xs text-foreground-subtle", "Database" }
                    span { class: "font-mono text-xs font-semibold tabular-nums text-foreground", "{db_gb} GB" }
                }
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-xs text-foreground-subtle", "Media Assets" }
                    span { class: "font-mono text-xs font-semibold tabular-nums text-foreground", "{assets_gb} GB" }
                }
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-xs text-foreground-subtle", "Audit Logs" }
                    span { class: "font-mono text-xs font-semibold tabular-nums text-foreground", "{logs_gb} GB" }
                }
            }

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                span { class: "font-mono text-xs tabular-nums text-foreground-muted",
                    "{current as u32} GB / 100 GB"
                }
                div { style: "display: flex; align-items: center; gap: 0.35rem;",
                    for preset in [28.0f64, 72.0f64, 94.0f64] {
                        button {
                            r#type: "button",
                            style: pill_style((current - preset).abs() < 0.5),
                            onclick: move |_| usage.set(preset),
                            "{preset as u32}%"
                        }
                    }
                }
            }
        }
    }
}
