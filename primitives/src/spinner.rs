//! Headless loading spinner primitive (`Spinner::Root`).

use dioxus_core::prelude::*;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Accessible status label announced by assistive technology. Defaults to `"Loading"`.
    #[props(default = "Loading".to_string())]
    pub label: String,

    /// Additional HTML attributes applied to the spinner container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom spinner graphic; renders an empty indicator span when omitted.
    #[props(default)]
    pub children: Element,
}

/// Accessible loading status indicator (`role="status"`, `aria-live="polite"`).
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Spinner;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Spinner::Root { label: "Saving changes" }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        span {
            role: "status",
            aria_live: "polite",
            aria_label: "{props.label}",
            "data-spinner": "",
            ..props.attributes,
            {props.children}
        }
    }
}
