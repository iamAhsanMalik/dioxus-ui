use dioxus::prelude::*;
use dioxus_components::collapsible::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-3 flex items-center justify-between",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Release Feed" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Expand to inspect the full changelog."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                    "3 updates"
                }
            }
            Collapsible {
                CollapsibleTrigger {
                    b { "Recent Activity" }
                }
                CollapsibleList {
                    CollapsibleItem { "Added a new feature to the collapsible component" }
                    CollapsibleContent {
                        CollapsibleItem { "Fixed a bug in the collapsible component" }
                        CollapsibleItem { "Updated the documentation for the collapsible component" }
                    }
                }
            }
        }
    }
}
