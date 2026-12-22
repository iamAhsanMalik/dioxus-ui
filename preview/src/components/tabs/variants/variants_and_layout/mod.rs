use dioxus::prelude::*;
use dioxus_components::tabs::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.4rem; width: 100%; max-width: 34rem;",
            for (label, variant) in [
                ("Underline", TabsVariant::Underline),
                ("Pill", TabsVariant::Pill),
                ("Enclosed", TabsVariant::Enclosed),
                ("Soft", TabsVariant::Soft),
                ("Ghost", TabsVariant::Ghost),
            ] {
                div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                    span { style: "font-size: 0.76rem; color: var(--secondary-color-5);", "{label}" }
                    Tabs { default_value: "overview", variant, size: TabsSize::Sm,
                        TabList {
                            TabTrigger { value: "overview", index: 0usize, "Overview" }
                            TabTrigger { value: "analytics", index: 1usize, "Analytics" }
                            TabTrigger { value: "settings", index: 2usize, "Settings" }
                        }
                        TabContent { value: "overview", index: 0usize, "Overview panel ({label})" }
                        TabContent { value: "analytics", index: 1usize, "Analytics panel ({label})" }
                        TabContent { value: "settings", index: 2usize, "Settings panel ({label})" }
                    }
                }
            }
            div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                span { style: "font-size: 0.76rem; color: var(--secondary-color-5);", "Vertical Layout" }
                Tabs { default_value: "general", variant: TabsVariant::Soft, layout: TabsLayout::Vertical, horizontal: false,
                    TabList {
                        TabTrigger { value: "general", index: 0usize, "General" }
                        TabTrigger { value: "billing", index: 1usize, "Billing" }
                        TabTrigger { value: "security", index: 2usize, "Security" }
                    }
                    TabContent { value: "general", index: 0usize, "Workspace name, language, and default locale." }
                    TabContent { value: "billing", index: 1usize, "Plan quota, invoices, and custom domain status." }
                    TabContent { value: "security", index: 2usize, "Passkeys, OAuth sessions, and audit logs." }
                }
            }
        }
    }
}
