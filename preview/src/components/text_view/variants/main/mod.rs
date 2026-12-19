use dioxus::prelude::*;
use dioxus_components::TextView;
use dioxus_components::text_view::TextView;

#[component]
pub fn Demo() -> Element {
    let mut copied = use_signal(String::new);
    let source = "# Dioxus UI\n\nZero-eval headless components.\n\n> Built for Dioxus 0.8\n\n- Pure Rust\n- Accessible ARIA\n\n```rust\nlet ready = true;\n```"
        .to_string();

    rsx! {
        div { class: "w-full max-w-xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Markdown Renderer" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Structured headings, blockquotes, lists, and copyable code fences."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "Markdown"
                }
            }
            TextView::Root { source, on_copy_code: move |code: String| copied.set(code) }
            div { class: "mt-3 flex items-center justify-between border-t border-border pt-2.5 text-xs",
                p {
                    class: "font-mono text-foreground-muted",
                    "data-text-view-copied": "{copied()}",
                    "Copied: {copied()}"
                }
                span { class: "text-[11px] text-foreground-subtle", "Click Copy code" }
            }
        }
    }
}
