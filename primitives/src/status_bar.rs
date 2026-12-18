//! Headless application status bar primitive (`StatusBar::Root`, `Section`, `Item`, `Separator`).

use dioxus_core::prelude::*;

/// Horizontal region alignment within [`Root`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusSectionAlign {
    /// Left / leading section.
    #[default]
    Start,
    /// Centered section.
    Center,
    /// Right / trailing section.
    End,
}

impl StatusSectionAlign {
    /// Returns the `data-align` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Accessible label for the status bar landmark.
    #[props(default = "Status bar".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the `<footer>` container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child [`Section`], [`Item`], and [`Separator`] elements.
    pub children: Element,
}

/// Bottom application status bar container (`role="status"`).
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::StatusBar;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         StatusBar::Root {
///             StatusBar::Section {
///                 align: StatusBar::StatusSectionAlign::Start,
///                 StatusBar::Item { "main" }
///             }
///             StatusBar::Section {
///                 align: StatusBar::StatusSectionAlign::End,
///                 StatusBar::Item { "UTF-8" }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        footer {
            role: "status",
            aria_label: "{props.aria_label}",
            "data-status-bar": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Section`].
#[derive(Props, Clone, PartialEq)]
pub struct SectionProps {
    /// Region alignment (`Start`, `Center`, or `End`).
    #[props(default)]
    pub align: StatusSectionAlign,

    /// Additional HTML attributes applied to the section container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child [`Item`] and [`Separator`] elements.
    pub children: Element,
}

/// Grouped region inside [`Root`].
#[component]
pub fn Section(props: SectionProps) -> Element {
    rsx! {
        div {
            "data-status-section": "",
            "data-align": props.align.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Optional click handler; renders a `<button>` when provided, otherwise a `<span>`.
    #[props(default)]
    pub onclick: Option<EventHandler<MouseEvent>>,

    /// Additional HTML attributes applied to the item element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Status indicator label or icon.
    pub children: Element,
}

/// Individual status readout or interactive action inside [`Section`].
#[component]
pub fn Item(props: ItemProps) -> Element {
    if let Some(handler) = props.onclick {
        rsx! {
            button {
                r#type: "button",
                "data-status-item": "",
                "data-interactive": "",
                onclick: move |evt| handler.call(evt),
                ..props.attributes,
                {props.children}
            }
        }
    } else {
        rsx! {
            span {
                "data-status-item": "",
                ..props.attributes,
                {props.children}
            }
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes applied to the separator element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Vertical divider between adjacent [`Item`] entries.
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    rsx! {
        span {
            role: "separator",
            aria_orientation: "vertical",
            aria_hidden: "true",
            "data-status-separator": "",
            ..props.attributes,
        }
    }
}
