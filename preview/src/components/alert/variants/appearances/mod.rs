use dioxus::prelude::*;
use dioxus_components::alert::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.8rem; width: 100%; max-width: 34rem;",
            Alert { variant: AlertVariant::Info, appearance: AlertAppearance::Soft,
                AlertTitle { "Soft Appearance" }
                AlertDescription { "Default tinted container for inline informational banners." }
            }
            Alert { variant: AlertVariant::Success, appearance: AlertAppearance::Outline,
                AlertTitle { "Outline Appearance" }
                AlertDescription { "Clean bordered banner with subtle semantic contrast." }
            }
            Alert { variant: AlertVariant::Warning, appearance: AlertAppearance::LeftAccent,
                AlertTitle { "Left Accent Appearance" }
                AlertDescription { "High-scanability left bar ideal for documentation callouts." }
            }
            Alert { variant: AlertVariant::Destructive, appearance: AlertAppearance::Solid,
                AlertTitle { "Solid Appearance" }
                AlertDescription { "Maximum emphasis for critical blocking alerts." }
            }
        }
    }
}
