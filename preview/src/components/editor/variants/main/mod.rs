use dioxus::prelude::*;
use dioxus_components::Editor;

#[component]
pub fn Demo() -> Element {
    let default_value = r#"fn main() {
    println!("Hello Dioxus");
}"#
    .to_string();

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 44rem; display: flex; flex-direction: column; gap: 0.75rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Code Editor" }
                    span { class: "text-xs text-foreground-muted",
                        "Line gutter, foldable blocks, and live cursor telemetry"
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.375rem;",
                    span {
                        class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] text-foreground-muted",
                        style: "white-space: nowrap;",
                        "Rust"
                    }
                    span {
                        class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] text-foreground-subtle",
                        style: "white-space: nowrap;",
                        "UTF-8"
                    }
                }
            }
            Editor::Root { default_value, language: "rust".to_string(),
                Editor::Toolbar { "src/main.rs" }
                Editor::Body {
                    Editor::Gutter {}
                    Editor::Input {}
                }
                Editor::Status {}
            }
        }
    }
}
