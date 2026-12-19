use dioxus::prelude::*;
use dioxus_components::Alert;
use dioxus_components::alert::{Alert, AlertVariant};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-lg rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4",
                h3 { class: "text-sm font-semibold text-foreground", "System Notices" }
                p { class: "mt-0.5 text-xs text-foreground-muted",
                    "Semantic ARIA live regions for status updates and urgent alerts."
                }
            }
            div { class: "flex flex-col gap-3",
                Alert::Root { variant: AlertVariant::Info,
                    Alert::Title { "System update" }
                    Alert::Description { "Dioxus 0.8 runtime optimizations are active." }
                }
                Alert::Root { variant: AlertVariant::Success,
                    Alert::Title { "Deployment verified" }
                    Alert::Description { "All 14 edge regions passed post-release health checks." }
                }
                Alert::Root { variant: AlertVariant::Warning,
                    Alert::Title { "Approaching quota" }
                    Alert::Description { "Preview builds have used 82% of monthly compute minutes." }
                }
                Alert::Root { variant: AlertVariant::Destructive,
                    Alert::Title { "Action required" }
                    Alert::Description { "Your API token expires in 24 hours." }
                }
            }
        }
    }
}
