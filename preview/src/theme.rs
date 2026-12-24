use dioxus::prelude::*;
use dioxus_icons::lucide::{Moon, Sun};
use dx_docs_kit::browser;
use dx_docs_kit::theme::{AccentTheme, ColorTheme};

/// Synchronizes persisted dark/light and accent preferences on the root document
/// using typed `web_sys` calls (zero `document::eval`).
pub fn theme_seed() {
    browser::save_theme(browser::load_theme());
    browser::save_accent(browser::load_accent());
}

/// Applies dark or light theme without `document::eval`.
pub fn set_theme(dark_mode: bool) {
    let next = if dark_mode {
        ColorTheme::Dark
    } else {
        ColorTheme::Light
    };
    browser::save_theme(next);
}

/// Applies accent preset (`neutral`, `ocean`, `emerald`, `rose`) without `document::eval`.
#[allow(dead_code)]
pub fn set_accent(accent: &str) {
    let next = match accent {
        "neutral" => AccentTheme::Neutral,
        "emerald" => AccentTheme::Emerald,
        "rose" => AccentTheme::Rose,
        _ => AccentTheme::Ocean,
    };
    browser::save_accent(next);
}

#[component]
pub fn DarkModeToggle() -> Element {
    let mut is_dark = use_signal(|| true);

    use_effect(move || {
        let saved = browser::load_theme() == ColorTheme::Dark;
        if *is_dark.peek() != saved {
            is_dark.set(saved);
        }
    });

    rsx! {
        button {
            class: "dx-dark-mode-toggle",
            r#type: "button",
            aria_label: if is_dark() { "Switch to light mode" } else { "Switch to dark mode" },
            onclick: move |_| {
                let next = !is_dark();
                is_dark.set(next);
                set_theme(next);
            },
            if is_dark() {
                Sun { size: "16px" }
            } else {
                Moon { size: "16px" }
            }
        }
    }
}
