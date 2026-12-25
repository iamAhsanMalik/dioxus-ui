use dioxus::prelude::*;
use dioxus_components::Slider;

#[component]
pub fn Demo() -> Element {
    let mut current_value = use_signal(|| 50.0);
    let val = current_value();

    let (level_label, level_color) = if val <= 0.5 {
        ("Muted", "#64748b")
    } else if val >= 80.0 {
        ("Loud", "#f59e0b")
    } else {
        ("Balanced", "#10b981")
    };

    let db_str = if val <= 0.5 {
        "-∞ dB".to_string()
    } else {
        let db = -36.0 + (val / 100.0) * 36.0;
        format!("{db:+.1} dB")
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 26rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Playback Volume" }
                    span { class: "text-xs text-foreground-subtle",
                        "Drag or use Arrow / Shift+Arrow keys to adjust."
                    }
                }
                span {
                    class: "font-mono text-sm font-semibold tabular-nums text-foreground",
                    style: "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155);",
                    "{val:.0}%"
                }
            }

            // Preserves exact Playwright anchor: Demo Slider starting at 50.0
            div { style: "display: flex; justify-content: center; padding: 0.35rem 0;",
                Slider::Root {
                    label: "Demo Slider",
                    horizontal: true,
                    min: 0.0,
                    max: 100.0,
                    step: 1.0,
                    default_value: 50.0,
                    on_value_change: move |value: f64| {
                        current_value.set(value);
                    },
                }
            }

            // Live Audio Level Bar + Readout
            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3.5 py-2.5",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; align-items: flex-end; gap: 0.22rem; height: 1.15rem;",
                    for idx in 1..=10 {
                        {
                            let active = val >= (idx as f64) * 10.0;
                            let h = 25 + idx * 7;
                            let bg = if active { level_color } else { "var(--border, #334155)" };
                            rsx! {
                                span {
                                    key: "{idx}",
                                    style: "width: 0.28rem; height: {h}%; border-radius: 2px; background: {bg}; transition: background 120ms ease;",
                                }
                            }
                        }
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.5rem;",
                    span { class: "font-mono text-xs tabular-nums text-foreground-muted", "{db_str}" }
                    span {
                        style: "padding: 0.14rem 0.5rem; border-radius: 9999px; background: {level_color}; color: #ffffff; font-size: 0.68rem; font-weight: 600;",
                        "{level_label}"
                    }
                }
            }
        }
    }
}
