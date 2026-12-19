use dioxus_components::theme::{ThemeMode, ThemeProvider, ThemeToggle};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        ThemeProvider {
            default_mode: ThemeMode::Light,
            sync_document: false,
            div { style: "padding: 1rem; border-radius: 0.5rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-1); color: var(--secondary-color-4); display: flex; align-items: center; gap: 1rem;",
                ThemeToggle { "Switch Theme" }
                span { "Theme-scoped preview surface" }
            }
        }
    }
}
