use dioxus::prelude::*;
use dioxus_components::List;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| "main.rs".to_string());

    let detail = match selected().as_str() {
        "lib.rs" => "Public crate exports · 42 lines",
        "Cargo.toml" => "Workspace package manifest · 3 dependencies",
        _ => "Application entry point · fn main()",
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-sm font-semibold text-foreground", "Project Files" }
                span { class: "font-mono text-xs text-foreground-subtle", "3 files · 2 sections" }
            }

            // Preserves exact Playwright list.spec.ts: 3 items (main.rs, lib.rs, Cargo.toml), keywords, keyboard nav
            List::Root {
                default_value: Some("main.rs".to_string()),
                on_select: move |val: String| selected.set(val),
                List::Search {}
                List::Content {
                    List::Section { id: "source".to_string(),
                        List::SectionHeader { "Source" }
                        List::Item {
                            value: "main.rs".to_string(),
                            keywords: "rust entry".to_string(),
                            "main.rs"
                        }
                        List::Item {
                            value: "lib.rs".to_string(),
                            keywords: "rust crate".to_string(),
                            "lib.rs"
                        }
                        List::SectionFooter { "2 Rust files" }
                    }
                    List::Section { id: "config".to_string(),
                        List::SectionHeader { "Config" }
                        List::Item {
                            value: "Cargo.toml".to_string(),
                            keywords: "manifest dependencies".to_string(),
                            "Cargo.toml"
                        }
                        List::SectionFooter { "1 manifest" }
                    }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                p {
                    class: "m-0 font-mono text-xs font-semibold text-foreground",
                    "data-list-selected": "{selected()}",
                    "Selected: {selected()}"
                }
                span { class: "font-mono text-xs text-foreground-muted", "{detail}" }
            }
        }
    }
}
