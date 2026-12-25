use dioxus::prelude::*;
use dioxus_components::label::Label;
use dioxus_components::textarea::{Textarea, TextareaVariant};

#[component]
pub fn Demo() -> Element {
    let mut description = use_signal(|| "sample text".to_string());
    let char_count = description.read().len();
    let word_count = description.read().split_whitespace().count();
    let pct = ((char_count as f64 / 280.0) * 100.0).min(100.0);

    let bar_color = if char_count > 240 {
        "#ef4444"
    } else if char_count > 180 {
        "#f59e0b"
    } else {
        "#4f46e5"
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 0.85rem;",

            div { style: "display: flex; flex-direction: column; gap: 0.45rem;",
                div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                    Label { html_for: "default", "Release Summary" }
                    div { style: "display: flex; align-items: center; gap: 0.5rem;",
                        span { class: "font-mono text-xs text-foreground-subtle", "{word_count}w" }
                        span { class: "font-mono text-xs tabular-nums text-foreground-subtle",
                            "{char_count} / 280"
                        }
                    }
                }
                Textarea {
                    id: "default",
                    variant: TextareaVariant::Default,
                    placeholder: "Enter your description",
                    value: description,
                    oninput: move |e: FormEvent| description.set(e.value()),
                }
                // Subtle character usage progress bar
                div {
                    style: "width: 100%; height: 0.25rem; border-radius: 9999px; background: var(--border, #334155); overflow: hidden;",
                    div {
                        style: "width: {pct:.1}%; height: 100%; background: {bar_color}; transition: width 120ms ease;",
                    }
                }
            }

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.4rem; flex-wrap: wrap;",
                div { style: "display: flex; align-items: center; gap: 0.35rem; flex-wrap: wrap;",
                    for (label, text) in [
                        ("Bug Fix", "Fixed keyboard focus trap inside nested modals."),
                        ("Feature", "Added Blitz-safe CSS tokens and accent presets."),
                    ] {
                        button {
                            r#type: "button",
                            style: "padding: 0.22rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; font-weight: 500; cursor: pointer;",
                            onclick: move |_| description.set(text.to_string()),
                            "+ {label}"
                        }
                    }
                }
                button {
                    r#type: "button",
                    style: "padding: 0.22rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; cursor: pointer;",
                    onclick: move |_| description.set(String::new()),
                    "Clear"
                }
            }

            // Preserves exact Playwright anchor #textarea-message
            p {
                id: "textarea-message",
                class: "m-0 rounded-lg border border-border bg-surface-subtle px-3 py-2 text-xs text-foreground-muted",
                "Description here: {description}"
            }
        }
    }
}
