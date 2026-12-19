use dioxus::prelude::*;
use dioxus_components::alert::{Alert, AlertDescription, AlertTitle, AlertVariant};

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
                Alert { variant: AlertVariant::Info,
                    AlertTitle { "System update" }
                    AlertDescription { "Dioxus 0.8 runtime optimizations are active." }
                }
                Alert { variant: AlertVariant::Success,
                    AlertTitle { "Deployment verified" }
                    AlertDescription { "All 14 edge regions passed post-release health checks." }
                }
                Alert { variant: AlertVariant::Warning,
                    AlertTitle { "Approaching quota" }
                    AlertDescription { "Preview builds have used 82% of monthly compute minutes." }
                }
                Alert { variant: AlertVariant::Destructive,
                    AlertTitle { "Action required" }
                    AlertDescription { "Your API token expires in 24 hours." }
                }
            }
        }
    }
}
