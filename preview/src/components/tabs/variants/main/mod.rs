use dioxus::prelude::*;
use dioxus_components::Tabs;
use dioxus_components::tabs::Tabs;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface-subtle p-5",
            Tabs::Root {
                default_value: "tab1".to_string(),
                horizontal: true,
                width: "100%",
                Tabs::List {
                    Tabs::Trigger { value: "tab1".to_string(), index: 0usize, "Tab 1" }
                    Tabs::Trigger { value: "tab2".to_string(), index: 1usize, "Tab 2" }
                    Tabs::Trigger { value: "tab3".to_string(), index: 2usize, "Tab 3" }
                }
                Tabs::Content { index: 0usize, value: "tab1".to_string(),
                    div { class: "mt-3 rounded-lg border border-border bg-surface p-4 text-sm font-medium text-foreground",
                        "Tab 1 Content"
                    }
                }
                Tabs::Content { index: 1usize, value: "tab2".to_string(),
                    div { class: "mt-3 rounded-lg border border-border bg-surface p-4 text-sm font-medium text-foreground",
                        "Tab 2 Content"
                    }
                }
                Tabs::Content { index: 2usize, value: "tab3".to_string(),
                    div { class: "mt-3 rounded-lg border border-border bg-surface p-4 text-sm font-medium text-foreground",
                        "Tab 3 Content"
                    }
                }
            }
        }
    }
}
