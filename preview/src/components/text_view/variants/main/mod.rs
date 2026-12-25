use dioxus::prelude::*;
use dioxus_components::TextView;

#[component]
pub fn Demo() -> Element {
    let mut copied = use_signal(String::new);
    let source = "# Dioxus UI\n\nZero-eval headless components.\n\n> Built for Dioxus 0.8\n\n- Pure Rust\n- Accessible ARIA\n\n```rust\nlet ready = true;\n```"
        .to_string();

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 38rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Structured Text View" }
                    span { class: "text-xs text-foreground-muted",
                        "Typed rich-text blocks with one-click code copy callback"
                    }
                }
                span {
                    class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] text-foreground-muted",
                    style: "white-space: nowrap;",
                    "Zero-eval"
                }
            }
            div { class: "rounded-lg border border-border bg-surface-subtle p-3.5",
                TextView::Root { source, on_copy_code: move |code: String| copied.set(code) }
            }
            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                p {
                    class: "m-0 font-mono text-xs text-foreground-muted",
                    "data-text-view-copied": "{copied()}",
                    "Copied: {copied()}"
                }
                if !copied().is_empty() {
                    span {
                        class: "rounded-full border border-border bg-surface px-2 py-0.5 font-mono text-[10px] font-medium text-foreground",
                        style: "white-space: nowrap;",
                        "Clipboard updated"
                    }
                }
            }
        }
    }
}
