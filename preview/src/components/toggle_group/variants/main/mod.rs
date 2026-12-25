use dioxus::prelude::*;
use dioxus_components::ToggleGroup;
use std::collections::HashSet;

#[component]
pub fn Demo() -> Element {
    let mut pressed = use_signal(HashSet::<usize>::new);

    let is_bold = pressed().contains(&0);
    let is_italic = pressed().contains(&1);
    let is_underline = pressed().contains(&2);

    let preview_style = format!(
        "font-size: 0.9rem; line-height: 1.5; font-weight: {}; font-style: {}; text-decoration: {};",
        if is_bold { "700" } else { "400" },
        if is_italic { "italic" } else { "normal" },
        if is_underline { "underline" } else { "none" },
    );

    let mut active_labels = Vec::new();
    if is_bold {
        active_labels.push("Bold");
    }
    if is_italic {
        active_labels.push("Italic");
    }
    if is_underline {
        active_labels.push("Underline");
    }
    let summary = if active_labels.is_empty() {
        "Plain text".to_string()
    } else {
        active_labels.join(" + ")
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Rich Text Formatting" }
                    span { class: "text-xs text-foreground-subtle",
                        "Use ArrowLeft / ArrowRight + Enter to toggle multiple styles."
                    }
                }
                span {
                    class: "font-mono text-xs text-foreground-muted",
                    style: "padding: 0.15rem 0.55rem; border-radius: 9999px; border: 1px solid var(--border, #334155); white-space: nowrap;",
                    "{summary}"
                }
            }

            // ToggleGroup (preserves exact Playwright anchors: B, I, U buttons initially off)
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                ToggleGroup::Root {
                    horizontal: true,
                    allow_multiple_pressed: true,
                    pressed: pressed(),
                    on_pressed_change: move |next| pressed.set(next),
                    ToggleGroup::Item { index: 0usize,
                        b { "B" }
                    }
                    ToggleGroup::Item { index: 1usize,
                        i { "I" }
                    }
                    ToggleGroup::Item { index: 2usize,
                        u { "U" }
                    }
                }
                span { class: "text-xs text-foreground-muted", "Multi-select enabled" }
            }

            // Live Styled Preview
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                style: "min-height: 4.5rem; display: flex; align-items: center;",
                p {
                    class: "m-0 text-foreground",
                    style: "{preview_style}",
                    "Dioxus UI primitives combine accessible keyboard navigation with zero-CLS layouts."
                }
            }
        }
    }
}
