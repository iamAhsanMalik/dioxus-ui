use super::super::component::{
    List, ListContent, ListItem, ListSearch, ListSection, ListSectionFooter, ListSectionHeader,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| "main.rs".to_string());

    rsx! {
        div { style: "width: 100%; max-width: 28rem; display: flex; flex-direction: column; gap: 0.5rem;",
            List {
                default_value: Some("main.rs".to_string()),
                on_select: move |val: String| selected.set(val),
                ListSearch {}
                ListContent {
                    ListSection {
                        id: "source".to_string(),
                        ListSectionHeader { "Source" }
                        ListItem {
                            value: "main.rs".to_string(),
                            keywords: "rust entry".to_string(),
                            "main.rs"
                        }
                        ListItem {
                            value: "lib.rs".to_string(),
                            keywords: "rust crate".to_string(),
                            "lib.rs"
                        }
                        ListSectionFooter { "2 Rust files" }
                    }
                    ListSection {
                        id: "config".to_string(),
                        ListSectionHeader { "Config" }
                        ListItem {
                            value: "Cargo.toml".to_string(),
                            keywords: "manifest dependencies".to_string(),
                            "Cargo.toml"
                        }
                        ListSectionFooter { "1 manifest" }
                    }
                }
            }
            p { "data-list-selected": "{selected()}", "Selected: {selected()}" }
        }
    }
}
