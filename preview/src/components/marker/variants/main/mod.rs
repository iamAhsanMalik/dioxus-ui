use dioxus_components::marker::{Marker, MarkerBadge, MarkerLabel, MarkerVariant};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut active_source = use_signal(|| String::from("None"));

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;",
                Marker {
                    variant: MarkerVariant::Citation,
                    index: Some(1),
                    interactive: true,
                    onclick: move |_| active_source.set("dioxus.dev".into()),
                    MarkerBadge { "1" }
                    MarkerLabel { "dioxus.dev" }
                }
                Marker {
                    variant: MarkerVariant::Success,
                    interactive: true,
                    onclick: move |_| active_source.set("verified".into()),
                    MarkerLabel { "Verified" }
                }
                Marker {
                    variant: MarkerVariant::Warning,
                    MarkerLabel { "Beta API" }
                }
            }
            p { "data-marker-active": "{active_source()}", "Clicked: {active_source()}" }
        }
    }
}
