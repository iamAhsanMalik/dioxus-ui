use dioxus::prelude::*;
use dioxus_components::TreeView;
use dioxus_components::tree_view::TreeView;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| String::from("None"));

    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-3 flex items-center justify-between gap-2",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Project Explorer" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Use arrow keys to expand, collapse, and navigate nodes."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "dioxus-app"
                }
            }
            div { class: "rounded-lg border border-border bg-surface-subtle p-2.5",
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
            div { class: "mt-3 flex items-center justify-between border-t border-border pt-2.5 text-xs",
                p {
                    class: "font-mono text-foreground-muted",
                    "data-tree-selected": "{selected()}",
                    "Selected: {selected()}"
                }
                span { class: "text-[11px] text-foreground-subtle", "← → ↑ ↓" }
            }
        }
    }
}
