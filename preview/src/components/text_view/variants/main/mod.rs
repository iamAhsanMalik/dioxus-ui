use dioxus_components::text_view::TextView;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut copied = use_signal(String::new);
    let source = "# Dioxus UI\n\nZero-eval headless components.\n\n> Built for Dioxus 0.8\n\n- Pure Rust\n- Accessible ARIA\n\n```rust\nlet ready = true;\n```".to_string();

    rsx! {
        div { style: "width: 100%; max-width: 36rem; display: flex; flex-direction: column; gap: 0.5rem;",
            TextView {
                source,
                on_copy_code: move |code: String| copied.set(code),
            }
            p { "data-text-view-copied": "{copied()}", "Copied: {copied()}" }
        }
    }
}
