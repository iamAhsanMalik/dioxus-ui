use dioxus::prelude::*;
use dioxus_components::toggle::Toggle;

#[component]
pub fn Demo() -> Element {
    let mut bold = use_signal(|| true);
    let mut italic = use_signal(|| false);
    let mut underline = use_signal(|| false);
    let mut pinned = use_signal(|| true);

    let active_summary = {
        let mut items = Vec::new();
        if bold() {
            items.push("Bold");
        }
        if italic() {
            items.push("Italic");
        }
        if underline() {
            items.push("Underline");
        }
        if items.is_empty() {
            "Plain text".to_string()
        } else {
            items.join(" · ")
        }
    };

    let preview_style = format!(
        "font-weight: {}; font-style: {}; text-decoration: {};",
        if bold() { "700" } else { "400" },
        if italic() { "italic" } else { "normal" },
        if underline() { "underline" } else { "none" },
    );

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex items-center justify-between gap-2",
                span { class: "text-sm font-semibold text-foreground", "Toggle States & Controls" }
                span { class: "font-mono text-xs text-foreground-muted", "{active_summary}" }
            }

            div { class: "flex flex-wrap items-center gap-2",
                Toggle {
                    pressed: bold(),
                    on_pressed_change: move |v| bold.set(v),
                    aria_label: "Toggle bold",
                    style: "width: 2.25rem; height: 2.25rem; font-weight: 700;",
                    "B"
                }
                Toggle {
                    pressed: italic(),
                    on_pressed_change: move |v| italic.set(v),
                    aria_label: "Toggle italic",
                    style: "width: 2.25rem; height: 2.25rem; font-style: italic;",
                    "I"
                }
                Toggle {
                    pressed: underline(),
                    on_pressed_change: move |v| underline.set(v),
                    aria_label: "Toggle underline",
                    style: "width: 2.25rem; height: 2.25rem; text-decoration: underline;",
                    "U"
                }
                Toggle {
                    default_pressed: true,
                    on_pressed_change: move |v| pinned.set(v),
                    aria_label: "Toggle pin",
                    style: "height: 2.25rem; padding: 0 0.75rem; font-size: 0.75rem;",
                    if pinned() { "Pinned" } else { "Pin" }
                }
            }

            div { class: "rounded-lg border border-border bg-surface px-3 py-2 text-sm text-foreground",
                style: "{preview_style}",
                "The quick brown fox jumps over the lazy dog."
            }

            div { class: "flex flex-wrap items-center gap-3 border-t border-border pt-3",
                span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                    "Disabled"
                }
                Toggle {
                    disabled: true,
                    default_pressed: false,
                    aria_label: "Disabled off toggle",
                    style: "height: 2rem; padding: 0 0.625rem; font-size: 0.75rem;",
                    "Off"
                }
                Toggle {
                    disabled: true,
                    default_pressed: true,
                    aria_label: "Disabled on toggle",
                    style: "height: 2rem; padding: 0 0.625rem; font-size: 0.75rem;",
                    "On"
                }
            }
        }
    }
}
