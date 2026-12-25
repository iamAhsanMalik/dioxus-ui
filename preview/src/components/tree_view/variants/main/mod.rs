use dioxus::prelude::*;
use dioxus_components::TreeView;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| String::from("None"));

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-3",
            div { class: "min-h-40 rounded-lg border border-border bg-surface-subtle p-2.5",
                TreeView::Root {
                    default_expanded: vec!["src".to_string()],
                    on_selected_change: move |vals: Vec<String>| {
                        selected.set(vals.first().cloned().unwrap_or_else(|| "None".into()));
                    },
                    TreeView::Item { value: "src".to_string(),
                        TreeView::Trigger {
                            TreeView::Indicator {}
                            "src"
                        }
                        TreeView::Content {
                            TreeView::Item { value: "src/main.rs".to_string(),
                                TreeView::Trigger { "main.rs" }
                            }
                            TreeView::Item { value: "src/lib.rs".to_string(),
                                TreeView::Trigger { "lib.rs" }
                            }
                        }
                    }
                    TreeView::Item { value: "docs".to_string(),
                        TreeView::Trigger {
                            TreeView::Indicator {}
                            "docs"
                        }
                        TreeView::Content {
                            TreeView::Item { value: "docs/guide.md".to_string(),
                                TreeView::Trigger { "guide.md" }
                            }
                        }
                    }
                }
            }
            p {
                class: "m-0 h-5 text-center font-mono text-xs text-foreground-muted",
                "data-tree-selected": "{selected()}",
                "Selected: {selected()}"
            }
        }
    }
}
