use dioxus::prelude::*;
use dioxus_components::toggle::Toggle;

#[component]
pub fn Demo() -> Element {
    let mut bold = use_signal(|| false);

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 26rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Formatting Toggle" }
                    span { class: "text-xs text-foreground-subtle",
                        "Click or press Space to toggle pressed state."
                    }
                }
                span {
                    class: "font-mono text-xs text-foreground-muted",
                    style: "padding: 0.15rem 0.5rem; border-radius: 9999px; border: 1px solid var(--border, #334155);",
                    if bold() { "Bold: On" } else { "Bold: Off" }
                }
            }

            // Preserves exact Playwright anchor: button named "B" initially data-state="off"
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                style: "display: flex; align-items: center; gap: 0.9rem;",
                Toggle {
                    width: "2.25rem",
                    height: "2.25rem",
                    pressed: bold(),
                    on_pressed_change: move |v| bold.set(v),
                    em { "B" }
                }
                span {
                    class: if bold() {
                        "text-sm font-bold text-foreground"
                    } else {
                        "text-sm text-foreground-muted"
                    },
                    "The quick brown fox jumps over the lazy dog."
                }
            }
        }
    }
}
