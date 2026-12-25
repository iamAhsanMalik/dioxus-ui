use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::spinner::{Spinner, SpinnerSize};
use std::time::Duration;

#[component]
pub fn Demo() -> Element {
    let mut syncing = use_signal(|| false);
    let mut last_sync = use_signal(|| "Idle — click to simulate async sync".to_string());

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 1.1rem;",

            div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                span { class: "text-sm font-semibold text-foreground", "Loading Indicators" }
                span { class: "text-xs text-foreground-subtle",
                    "Accessible role=\"status\" spinners across Sm, Md, and Lg scales."
                }
            }

            // 3 Size Presets (preserves role="status" name="Syncing workspace")
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                style: "display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 0.75rem; text-align: center;",
                div { style: "display: flex; flex-direction: column; align-items: center; gap: 0.5rem;",
                    Spinner { size: SpinnerSize::Sm, label: "Loading small" }
                    span { class: "font-mono text-xs text-foreground-muted", "Small (Sm)" }
                }
                div { style: "display: flex; flex-direction: column; align-items: center; gap: 0.5rem;",
                    Spinner { size: SpinnerSize::Md, label: "Syncing workspace" }
                    span { class: "font-mono text-xs text-foreground-muted", "Medium (Md)" }
                }
                div { style: "display: flex; flex-direction: column; align-items: center; gap: 0.5rem;",
                    Spinner { size: SpinnerSize::Lg, label: "Loading large" }
                    span { class: "font-mono text-xs text-foreground-muted", "Large (Lg)" }
                }
            }

            // Interactive Async Button Demo (zero CLS)
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                span { class: "font-mono text-xs text-foreground-muted", "{last_sync}" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Primary,
                    size: ButtonSize::Sm,
                    disabled: syncing(),
                    style: "min-width: 9.5rem;",
                    onclick: move |_| {
                        syncing.set(true);
                        last_sync.set("Syncing workspace state...".to_string());
                        spawn(async move {
                            dioxus_timers::sleep(Duration::from_millis(1200)).await;
                            syncing.set(false);
                            last_sync.set("✓ Synced just now".to_string());
                        });
                    },
                    if syncing() {
                        span { style: "display: inline-flex; align-items: center; gap: 0.45rem;",
                            Spinner { size: SpinnerSize::Sm, label: "Running sync" }
                            "Syncing..."
                        }
                    } else {
                        "Simulate Sync"
                    }
                }
            }
        }
    }
}
