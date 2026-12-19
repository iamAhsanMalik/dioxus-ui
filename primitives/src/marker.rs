//! Headless inline marker / citation pill primitive (`Marker::Root`, `Icon`, `Label`, `Badge`)
//! for AI citations, inline highlights, and status callouts.

use crate::data_flag;
use dioxus_core::prelude::*;

/// Semantic visual variant for [`Root`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MarkerVariant {
    /// Inline numbered source citation (e.g. `[1]`).
    #[default]
    Citation,
    /// Highlighted entity or keyword marker.
    Highlight,
    /// Informational marker.
    Info,
    /// Positive / verified marker.
    Success,
    /// Warning / caution marker.
    Warning,
    /// Error / issue marker.
    Error,
}

impl MarkerVariant {
    /// Returns the `data-variant` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Citation => "citation",
            Self::Highlight => "highlight",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Semantic style variant. Defaults to [`MarkerVariant::Citation`].
    #[props(default)]
    pub variant: ReadSignal<MarkerVariant>,

    /// Optional citation or sequence index (exposed as `data-index`).
    #[props(default)]
    pub index: Option<usize>,

    /// Whether clicking the marker triggers an interactive action (renders a `<button>`).
    #[props(default)]
    pub interactive: bool,

    /// Optional accessible label.
    #[props(default)]
    pub aria_label: Option<String>,

    /// Click callback invoked when `interactive` is `true` or when clicked.
    #[props(default)]
    pub onclick: Callback<MouseEvent>,

    /// Additional HTML attributes applied to the marker element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Marker contents (`Icon`, `Label`, `Badge`, or inline text).
    pub children: Element,
}

/// Inline citation, highlight, or status marker.
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Marker;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Marker::Root {
///             variant: Marker::MarkerVariant::Citation,
///             index: Some(1),
///             interactive: true,
///             Marker::Badge { "1" }
///             Marker::Label { "dioxus.dev" }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let variant = (props.variant)();
    let idx_attr = props.index.map(|i| i.to_string());

    if props.interactive {
        rsx! {
            button {
                r#type: "button",
                aria_label: props.aria_label,
                "data-marker-root": "",
                "data-variant": variant.as_str(),
                "data-index": idx_attr,
                "data-interactive": data_flag(true),
                onclick: move |evt| props.onclick.call(evt),
                ..props.attributes,
                {props.children}
            }
        }
    } else {
        let role = props.aria_label.is_some().then_some("img");
        rsx! {
            span {
                role,
                aria_label: props.aria_label,
                "data-marker-root": "",
                "data-variant": variant.as_str(),
                "data-index": idx_attr,
                ..props.attributes,
                {props.children}
            }
        }
    }
}

/// Props for [`Icon`].
#[derive(Props, Clone, PartialEq)]
pub struct IconProps {
    /// Additional HTML attributes applied to the icon slot.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Icon content.
    pub children: Element,
}

/// Leading decorative icon slot inside [`Root`].
#[component]
pub fn Icon(props: IconProps) -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            "data-marker-icon": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Label`].
#[derive(Props, Clone, PartialEq)]
pub struct LabelProps {
    /// Additional HTML attributes applied to the label span.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Text label.
    pub children: Element,
}

/// Text label inside [`Root`].
#[component]
pub fn Label(props: LabelProps) -> Element {
    rsx! {
        span {
            "data-marker-label": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Badge`].
#[derive(Props, Clone, PartialEq)]
pub struct BadgeProps {
    /// Additional HTML attributes applied to the badge span.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Short index or counter text.
    pub children: Element,
}

/// Compact numeric or short badge inside [`Root`].
#[component]
pub fn Badge(props: BadgeProps) -> Element {
    rsx! {
        span {
            "data-marker-badge": "",
            ..props.attributes,
            {props.children}
        }
    }
}
