use dioxus_components::alert::{Alert, AlertDescription, AlertTitle, AlertVariant};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem; width: 100%; max-width: 28rem;",
            Alert {
                variant: AlertVariant::Info,
                AlertTitle { "System update" }
                AlertDescription { "Dioxus 0.8 runtime optimizations are active." }
            }
            Alert {
                variant: AlertVariant::Destructive,
                AlertTitle { "Action required" }
                AlertDescription { "Your API token expires in 24 hours." }
            }
        }
    }
}
