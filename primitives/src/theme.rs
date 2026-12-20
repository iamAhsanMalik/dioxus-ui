//! Headless theme provider primitive (`Theme::Provider`, `Theme::Toggle`, `use_theme`) with
//! typed `web_sys` `data-theme` synchronization and optional `localStorage` persistence
//! (zero `document::eval`).

use crate::use_controlled;
use dioxus_core::prelude::*;

/// Color scheme mode managed by [`Provider`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    /// Follow the user's OS `prefers-color-scheme` setting.
    #[default]
    System,
    /// Force light theme (`data-theme="light"`).
    Light,
    /// Force dark theme (`data-theme="dark"`).
    Dark,
}

impl ThemeMode {
    /// Returns the string representation (`"system"`, `"light"`, or `"dark"`).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// Parse a stored mode string into [`ThemeMode`].
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            "system" => Some(Self::System),
            _ => None,
        }
    }

    /// Cycle between `Light -> Dark -> System -> Light`.
    pub fn next(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
            Self::System => Self::Light,
        }
    }
}

/// Reactive theme context returned by [`use_theme`].
#[derive(Clone, Copy)]
pub struct ThemeContext {
    /// Current active [`ThemeMode`].
    pub mode: Memo<ThemeMode>,
    /// Update the active [`ThemeMode`].
    pub set_mode: Callback<ThemeMode>,
}

impl ThemeContext {
    /// Toggle directly between [`ThemeMode::Light`] and [`ThemeMode::Dark`].
    pub fn toggle_light_dark(&self) {
        let next = match (self.mode)() {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light | ThemeMode::System => ThemeMode::Dark,
        };
        self.set_mode.call(next);
    }
}

/// Access the nearest [`Provider`]'s reactive [`ThemeContext`].
pub fn use_theme() -> ThemeContext {
    use_context::<ThemeContext>()
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn read_persisted_mode(key: &str) -> Option<ThemeMode> {
    let raw = web_sys::window()?
        .local_storage()
        .ok()
        .flatten()?
        .get_item(key)
        .ok()
        .flatten()?;
    ThemeMode::parse(&raw)
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn read_persisted_mode(_key: &str) -> Option<ThemeMode> {
    None
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn sync_dom_and_storage(mode: ThemeMode, persist_key: Option<&str>, sync_document: bool) {
    if let Some(window) = web_sys::window() {
        if sync_document {
            if let Some(root) = window.document().and_then(|d| d.document_element()) {
                match mode {
                    ThemeMode::Light => {
                        let _ = root.set_attribute("data-theme", "light");
                    }
                    ThemeMode::Dark => {
                        let _ = root.set_attribute("data-theme", "dark");
                    }
                    ThemeMode::System => {
                        let _ = root.remove_attribute("data-theme");
                    }
                }
            }
        }
        if let Some(key) = persist_key {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item(key, mode.as_str());
            }
        }
    }
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn sync_dom_and_storage(_mode: ThemeMode, _persist_key: Option<&str>, _sync_document: bool) {}

/// Props for [`Provider`].
#[derive(Props, Clone, PartialEq)]
pub struct ProviderProps {
    /// Controlled theme mode.
    #[props(default)]
    pub mode: ReadSignal<Option<ThemeMode>>,

    /// Initial theme mode when uncontrolled. Defaults to [`ThemeMode::System`].
    #[props(default)]
    pub default_mode: ThemeMode,

    /// Callback invoked when the theme mode changes.
    #[props(default)]
    pub on_mode_change: Callback<ThemeMode>,

    /// Optional `localStorage` key for persisting the user's chosen theme.
    #[props(default)]
    pub persist_key: Option<&'static str>,

    /// Whether to synchronize `data-theme` onto the document root (`<html>`).
    /// Set to `false` for locally scoped theme preview surfaces.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub sync_document: ReadSignal<bool>,

    /// Additional HTML attributes applied to the theme wrapper `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Application subtree receiving [`ThemeContext`].
    pub children: Element,
}

/// App-level theme provider synchronizing `data-theme` on both the container and `<html>`.
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Theme;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Theme::Provider {
///             default_mode: Theme::ThemeMode::Dark,
///             Theme::Toggle { "Switch theme" }
///         }
///     }
/// }
/// ```
#[component]
pub fn Provider(props: ProviderProps) -> Element {
    let (mode, set_mode) = use_controlled(props.mode, props.default_mode, props.on_mode_change);
    let persist_key = props.persist_key;
    let mut hydrated = use_signal(|| false);

    use_effect(move || {
        if !*hydrated.peek() {
            hydrated.set(true);
            if (props.mode)().is_none() {
                if let Some(persisted) = persist_key.and_then(read_persisted_mode) {
                    set_mode.call(persisted);
                    sync_dom_and_storage(persisted, persist_key, (props.sync_document)());
                    return;
                }
            }
        }
        sync_dom_and_storage(mode(), persist_key, (props.sync_document)());
    });

    use_context_provider(|| ThemeContext { mode, set_mode });

    let current = mode();
    let data_theme = match current {
        ThemeMode::Light => Some("light"),
        ThemeMode::Dark => Some("dark"),
        ThemeMode::System => None,
    };

    rsx! {
        div {
            "data-theme": data_theme,
            "data-theme-mode": current.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Toggle`].
#[derive(Props, Clone, PartialEq)]
pub struct ToggleProps {
    /// When `true`, cycles `Light -> Dark -> System`; otherwise toggles `Light <-> Dark`.
    #[props(default)]
    pub cycle_system: bool,

    /// Additional HTML attributes applied to the toggle button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom button content (defaults to the current mode name).
    #[props(default)]
    pub children: Element,
}

/// Accessible button that toggles or cycles the nearest [`Provider`]'s theme.
#[component]
pub fn Toggle(props: ToggleProps) -> Element {
    let ctx = use_theme();
    let current = (ctx.mode)();
    let has_children = props.children != VNode::empty();

    let aria_label = format!("Toggle color theme (current: {})", current.as_str());

    rsx! {
        button {
            r#type: "button",
            aria_label: "{aria_label}",
            "data-theme-toggle": "",
            "data-theme-mode": current.as_str(),
            onclick: move |_| {
                if props.cycle_system {
                    ctx.set_mode.call((ctx.mode)().next());
                } else {
                    ctx.toggle_light_dark();
                }
            },
            ..props.attributes,
            if has_children {
                {props.children}
            } else {
                "{current.as_str()}"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_mode_parse_and_cycle() {
        assert_eq!(ThemeMode::parse("dark"), Some(ThemeMode::Dark));
        assert_eq!(ThemeMode::parse("light"), Some(ThemeMode::Light));
        assert_eq!(ThemeMode::parse("system"), Some(ThemeMode::System));
        assert_eq!(ThemeMode::parse("unknown"), None);
        assert_eq!(ThemeMode::Light.next(), ThemeMode::Dark);
        assert_eq!(ThemeMode::Dark.next(), ThemeMode::System);
        assert_eq!(ThemeMode::System.next(), ThemeMode::Light);
    }
}
