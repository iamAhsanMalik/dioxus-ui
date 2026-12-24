use dioxus::prelude::*;
use dioxus_components::TextView;

#[component]
pub fn Demo() -> Element {
    let mut copied = use_signal(String::new);
    let source = "# Dioxus UI\n\nZero-eval headless components.\n\n> Built for Dioxus 0.8\n\n- Pure Rust\n- Accessible ARIA\n\n```rust\nlet ready = true;\n```"
        .to_string();

    rsx! {
        div { class: "flex w-full max-w-xl flex-col gap-3",
            TextView::Root { source, on_copy_code: move |code: String| copied.set(code) }
            p {
                class: "m-0 h-5 text-center font-mono text-xs text-foreground-muted",
                "data-text-view-copied": "{copied()}",
                "Copied: {copied()}"
            }
        }
    }
}
