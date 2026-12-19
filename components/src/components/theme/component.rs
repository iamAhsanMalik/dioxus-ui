use dioxus::prelude::*;
use dioxus_primitives::Theme as ThemePrimitive;
pub use dioxus_primitives::Theme::{use_theme, ThemeContext, ThemeMode};

#[css_module("/src/components/theme/style.css")]
pub struct Styles;

#[component]
pub fn ThemeProvider(props: ThemePrimitive::ProviderProps) -> Element {
    rsx! {
        ThemePrimitive::Provider {
            class: Styles::dx_theme_root,
            mode: props.mode,
            default_mode: props.default_mode,
            on_mode_change: props.on_mode_change,
            persist_key: props.persist_key,
            sync_document: props.sync_document,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn ThemeToggle(props: ThemePrimitive::ToggleProps) -> Element {
    rsx! {
        ThemePrimitive::Toggle {
            class: Styles::dx_theme_toggle,
            cycle_system: props.cycle_system,
            attributes: props.attributes,
            {props.children}
        }
    }
}
