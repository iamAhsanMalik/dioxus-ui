use dioxus::prelude::*;
use dioxus_components::list::{
    List, ListContent, ListItem, ListSearch, ListSection, ListSectionFooter, ListSectionHeader,
};

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| "main.rs".to_string());

    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-3 flex items-center justify-between gap-2",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Quick File Switcher" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Filter sectioned items by filename or keywords."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "3 files"
                }
            }
            List {
                default_value: Some("main.rs".to_string()),
                on_select: move |val: String| selected.set(val),
                ListSearch {}
                ListContent {
                    ListSection { id: "source".to_string(),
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
                    ListSection { id: "config".to_string(),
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
            div { class: "mt-3 flex items-center justify-between border-t border-border pt-2.5 text-xs",
                p {
                    class: "font-mono text-foreground-muted",
                    "data-list-selected": "{selected()}",
                    "Selected: {selected()}"
                }
                span { class: "text-[11px] text-foreground-subtle", "Try \"manifest\"" }
            }
        }
    }
}
