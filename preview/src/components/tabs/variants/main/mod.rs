use dioxus::prelude::*;
use dioxus_components::tabs::{TabContent, TabList, TabTrigger, Tabs};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface-subtle p-5",
            Tabs {
                default_value: "tab1".to_string(),
                horizontal: true,
                width: "100%",
                TabList {
                    TabTrigger { value: "tab1".to_string(), index: 0usize, "Tab 1" }
                    TabTrigger { value: "tab2".to_string(), index: 1usize, "Tab 2" }
                    TabTrigger { value: "tab3".to_string(), index: 2usize, "Tab 3" }
                }
                TabContent { index: 0usize, value: "tab1".to_string(),
                    div { class: "mt-3 flex flex-col gap-1 rounded-lg border border-border bg-surface p-4",
                        span { class: "text-sm font-semibold text-foreground", "Tab 1 Content" }
                        span { class: "text-xs text-foreground-subtle",
                            "Manage workspace profile, default locale, and display preferences."
                        }
                    }
                }
                TabContent { index: 1usize, value: "tab2".to_string(),
                    div { class: "mt-3 flex flex-col gap-1 rounded-lg border border-border bg-surface p-4",
                        span { class: "text-sm font-semibold text-foreground", "Tab 2 Content" }
                        span { class: "text-xs text-foreground-subtle",
                            "Review active API tokens, webhook secrets, and OAuth scopes."
                        }
                    }
                }
                TabContent { index: 2usize, value: "tab3".to_string(),
                    div { class: "mt-3 flex flex-col gap-1 rounded-lg border border-border bg-surface p-4",
                        span { class: "text-sm font-semibold text-foreground", "Tab 3 Content" }
                        span { class: "text-xs text-foreground-subtle",
                            "Inspect monthly seat usage, invoices, and plan upgrades."
                        }
                    }
                }
            }
        }
    }
}
