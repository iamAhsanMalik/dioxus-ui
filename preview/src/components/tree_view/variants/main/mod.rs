use dioxus::prelude::*;
use dioxus_components::TreeView;

fn node_details(path: &str) -> (&'static str, &'static str, &'static str) {
    match path {
        "src" => ("Directory", "2 files", "Core Rust crate source files"),
        "src/main.rs" => ("Rust Binary", "1.8 KB", "Application entry point and router bootstrap"),
        "src/lib.rs" => ("Rust Library", "4.2 KB", "Public component re-exports and theme tokens"),
        "docs" => ("Directory", "1 file", "Architecture guides and migration references"),
        "docs/guide.md" => ("Markdown", "3.1 KB", "Getting started guide for Dioxus 0.8"),
        _ => ("None", "—", "Select any folder or file to inspect metadata"),
    }
}

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| String::from("None"));
    let (kind, size, summary) = node_details(&selected());

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 34rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Project File Tree" }
                    span { class: "text-xs text-foreground-muted",
                        "Use Arrow keys to navigate, expand, and select nodes"
                    }
                }
                span {
                    class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] text-foreground-muted",
                    style: "white-space: nowrap;",
                    "dioxus-ui"
                }
            }
            div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(13rem, 1fr)); gap: 0.75rem;",
                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-2.5",
                    style: "min-height: 11rem;",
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
                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-3",
                    style: "display: flex; flex-direction: column; justify-content: space-between; gap: 0.75rem;",
                    div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                        span { class: "text-xs font-semibold text-foreground", "Node Inspector" }
                        div { style: "display: grid; grid-template-columns: 4.5rem 1fr; gap: 0.25rem 0.5rem; font-size: 0.75rem;",
                            span { class: "text-foreground-subtle", "Type" }
                            span { class: "font-medium text-foreground", "{kind}" }
                            span { class: "text-foreground-subtle", "Size" }
                            span { class: "font-mono text-foreground", "{size}" }
                        }
                        p {
                            class: "m-0 text-xs text-foreground-muted",
                            style: "line-height: 1.45;",
                            "{summary}"
                        }
                    }
                    p {
                        class: "m-0 rounded-md border border-border bg-surface px-2.5 py-1.5 font-mono text-xs text-foreground-muted",
                        "data-tree-selected": "{selected()}",
                        "Selected: {selected()}"
                    }
                }
            }
        }
    }
}
