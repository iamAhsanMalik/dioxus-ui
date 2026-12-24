use dioxus::prelude::*;
use dioxus_components::Alert;
use dioxus_components::alert::AlertVariant;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-lg flex-col gap-3",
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
