use dioxus::prelude::*;
use dioxus_components::Tabs;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-md",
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
                    div { class: "mt-3 min-h-24 rounded-lg border border-border bg-surface p-4 text-sm text-foreground",
                        p { class: "m-0 font-medium", "Tab 1 Content" }
                        p { class: "mt-1 mb-0 text-xs text-foreground-subtle",
                            "Manage your profile details, avatar, and public workspace handle."
                        }
                    }
                }
                Tabs::Content { index: 1usize, value: "tab2".to_string(),
                    div { class: "mt-3 min-h-24 rounded-lg border border-border bg-surface p-4 text-sm text-foreground",
                        p { class: "m-0 font-medium", "Tab 2 Content" }
                        p { class: "mt-1 mb-0 text-xs text-foreground-subtle",
                            "Update your password, active sessions, and two-factor authentication."
                        }
                    }
                }
                Tabs::Content { index: 2usize, value: "tab3".to_string(),
                    div { class: "mt-3 min-h-24 rounded-lg border border-border bg-surface p-4 text-sm text-foreground",
                        p { class: "m-0 font-medium", "Tab 3 Content" }
                        p { class: "mt-1 mb-0 text-xs text-foreground-subtle",
                            "Configure email alerts, release digests, and team mentions."
                        }
                    }
                }
            }
        }
    }
}
