use dioxus_components::theme::{ThemeMode, ThemeProvider, ThemeToggle};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        ThemeProvider {
            default_mode: ThemeMode::Light,
            div { style: "padding: 1rem; display: flex; align-items: center; gap: 1rem;",
                ThemeToggle { "Switch Theme" }
                span { "Theme-scoped preview surface" }
            }
        }
    }
}
