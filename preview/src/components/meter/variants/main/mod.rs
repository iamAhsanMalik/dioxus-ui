use dioxus_components::meter::{Meter, MeterIndicator, MeterLabel, MeterTrack, MeterValue};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "width: 100%; max-width: 22rem;",
            Meter {
                value: 72.0,
                min: 0.0,
                max: 100.0,
                MeterLabel { "Storage Used" }
                MeterValue {}
                MeterTrack { MeterIndicator {} }
            }
        }
    }
}
