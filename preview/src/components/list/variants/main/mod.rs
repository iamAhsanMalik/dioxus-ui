use dioxus::prelude::*;
use dioxus_components::List;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| "main.rs".to_string());

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3",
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
            p {
                class: "m-0 h-5 text-center font-mono text-xs text-foreground-muted",
                "data-list-selected": "{selected()}",
                "Selected: {selected()}"
            }
        }
    }
}
