use dioxus_components::spinner::{Spinner, SpinnerSize};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; gap: 1rem; align-items: center;",
            Spinner { size: SpinnerSize::Sm, label: "Loading small" }
            Spinner { size: SpinnerSize::Md, label: "Syncing workspace" }
            Spinner { size: SpinnerSize::Lg, label: "Loading large" }
        }
    }
}
