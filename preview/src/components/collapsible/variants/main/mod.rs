use dioxus::prelude::*;
use dioxus_components::Collapsible;

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; min-height: 13rem; display: flex; flex-direction: column; gap: 0.75rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Repository Feed" }
                    span { class: "text-xs text-foreground-subtle",
                        "Expandable audit log with accessible disclosure state."
                    }
                }
                span {
                    class: "font-mono text-xs text-foreground-muted",
                    style: "padding: 0.15rem 0.5rem; border-radius: 9999px; border: 1px solid var(--border, #334155);",
                    if open() { "3 items" } else { "1 pinned" }
                }
            }

            // Preserves Playwright anchors: button "Recent Activity" and text "Fixed a bug in the collapsible component"
            Collapsible::Root {
                open: open(),
                on_open_change: move |next| open.set(next),
                Collapsible::Trigger {
                    b { "Recent Activity" }
                }
                Collapsible::List {
                    Collapsible::Item { "Added a new feature to the collapsible component" }
                    Collapsible::Content {
                        Collapsible::Item { "Fixed a bug in the collapsible component" }
                        Collapsible::Item { "Updated the documentation for the collapsible component" }
                    }
                }
            }
        }
    }
}
