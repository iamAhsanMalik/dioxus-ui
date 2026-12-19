use dioxus::prelude::*;
use dioxus_components::Collapsible;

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
            Collapsible::Root {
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
