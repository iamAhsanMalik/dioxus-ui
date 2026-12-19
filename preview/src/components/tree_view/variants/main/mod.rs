use dioxus_components::tree_view::{
    TreeView, TreeViewContent, TreeViewIndicator, TreeViewItem, TreeViewTrigger,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| String::from("None"));

    rsx! {
        div { style: "width: 100%; max-width: 22rem; display: flex; flex-direction: column; gap: 0.5rem;",
            TreeView {
                default_expanded: vec!["src".to_string()],
                on_selected_change: move |vals: Vec<String>| {
                    selected.set(vals.first().cloned().unwrap_or_else(|| "None".into()));
                },
                TreeViewItem {
                    value: "src".to_string(),
                    TreeViewTrigger {
                        TreeViewIndicator {}
                        "src"
                    }
                    TreeViewContent {
                        TreeViewItem {
                            value: "src/main.rs".to_string(),
                            TreeViewTrigger { "main.rs" }
                        }
                        TreeViewItem {
                            value: "src/lib.rs".to_string(),
                            TreeViewTrigger { "lib.rs" }
                        }
                    }
                }
                TreeViewItem {
                    value: "docs".to_string(),
                    TreeViewTrigger {
                        TreeViewIndicator {}
                        "docs"
                    }
                    TreeViewContent {
                        TreeViewItem {
                            value: "docs/guide.md".to_string(),
                            TreeViewTrigger { "guide.md" }
                        }
                    }
                }
            }
            p { "data-tree-selected": "{selected()}", "Selected: {selected()}" }
        }
    }
}
