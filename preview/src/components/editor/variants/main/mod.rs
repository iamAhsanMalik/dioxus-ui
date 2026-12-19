use dioxus::prelude::*;
use dioxus_components::Editor;
use dioxus_components::editor::Editor;

#[component]
pub fn Demo() -> Element {
    let default_value = r#"fn main() {
    println!("Hello Dioxus");
}"#
    .to_string();

    rsx! {
        div { class: "w-full max-w-2xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Code Editor" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Live line numbers, fold markers, and cursor position tracking."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "Rust · UTF-8"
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
