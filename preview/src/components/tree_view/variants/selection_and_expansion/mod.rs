use dioxus::prelude::*;
use dioxus_components::TreeView;

const ALL_BRANCHES: &[&str] = &["packages", "packages/core", "packages/ui", "docs"];

#[component]
pub fn Demo() -> Element {
    let mut expanded = use_signal(|| vec!["packages".to_string(), "packages/ui".to_string()]);
    let mut selected = use_signal(|| vec!["packages/ui/button.rs".to_string()]);
    let mut multi_select = use_signal(|| true);

    let expanded_count = expanded().len();
    let selected_summary = if selected().is_empty() {
        "None".to_string()
    } else {
        selected().join(", ")
    };

    rsx! {
        div {
            id: "w3-tree-view-root",
            class: "w-full max-w-lg rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground",
                        "Controlled Selection & Expansion"
                    }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Multi-select tree with expand/collapse controls and a disabled node."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "{expanded_count} open"
                }
            }

            div { class: "mb-3 flex flex-wrap items-center justify-between gap-2",
                div { class: "flex flex-wrap items-center gap-1.5",
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground",
                        onclick: move |_| {
                            expanded.set(ALL_BRANCHES.iter().map(|s| (*s).to_string()).collect());
                        },
                        "Expand all"
                    }
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground",
                        onclick: move |_| expanded.set(Vec::new()),
                        "Collapse all"
                    }
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground",
                        onclick: move |_| selected.set(Vec::new()),
                        "Clear selection"
                    }
                }
                div { class: "flex items-center gap-2",
                    input {
                        id: "w3-tree-view-multi",
                        r#type: "checkbox",
                        checked: multi_select(),
                        onchange: move |evt| multi_select.set(evt.checked()),
                    }
                    label {
                        r#for: "w3-tree-view-multi",
                        class: "text-xs text-foreground-muted",
                        "Multi-select"
                    }
                }
            }

            div { class: "rounded-lg border border-border bg-surface-subtle p-2.5",
                TreeView::Root {
                    aria_label: "Workspace package tree".to_string(),
                    expanded: Some(expanded()),
                    on_expanded_change: move |next: Vec<String>| expanded.set(next),
                    selected: Some(selected()),
                    on_selected_change: move |next: Vec<String>| selected.set(next),
                    multi_select: multi_select(),
                    TreeView::Item { value: "packages".to_string(),
                        TreeView::Trigger {
                            TreeView::Indicator {}
                            "packages"
                        }
                        TreeView::Content {
                            TreeView::Item { value: "packages/core".to_string(),
                                TreeView::Trigger {
                                    TreeView::Indicator {}
                                    "core"
                                }
                                TreeView::Content {
                                    TreeView::Item { value: "packages/core/state.rs".to_string(),
                                        TreeView::Trigger { "state.rs" }
                                    }
                                    TreeView::Item {
                                        value: "packages/core/archived.rs".to_string(),
                                        disabled: true,
                                        TreeView::Trigger { "archived.rs (disabled)" }
                                    }
                                }
                            }
                            TreeView::Item { value: "packages/ui".to_string(),
                                TreeView::Trigger {
                                    TreeView::Indicator {}
                                    "ui"
                                }
                                TreeView::Content {
                                    TreeView::Item { value: "packages/ui/button.rs".to_string(),
                                        TreeView::Trigger { "button.rs" }
                                    }
                                    TreeView::Item { value: "packages/ui/dialog.rs".to_string(),
                                        TreeView::Trigger { "dialog.rs" }
                                    }
                                }
                            }
                        }
                    }
                    TreeView::Item { value: "docs".to_string(),
                        TreeView::Trigger {
                            TreeView::Indicator {}
                            "docs"
                        }
                        TreeView::Content {
                            TreeView::Item { value: "docs/migration.md".to_string(),
                                TreeView::Trigger { "migration.md" }
                            }
                        }
                    }
                }
            }

            div { class: "mt-3 flex flex-col gap-1 border-t border-border pt-2.5 text-xs",
                p {
                    class: "font-mono text-foreground-muted",
                    "Selected ({selected().len()}): {selected_summary}"
                }
            }
        }
    }
}
