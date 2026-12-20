use dioxus::prelude::*;
use dioxus_icons::lucide::{BadgeCheck, X};
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/badge/style.css")]
pub struct Styles;

#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum BadgeVariant {
    #[default]
    Primary,
    Secondary,
    Destructive,
    Success,
    Warning,
    Info,
    Outline,
}

impl BadgeVariant {
    pub fn class(&self) -> &'static str {
        match self {
            BadgeVariant::Primary => "primary",
            BadgeVariant::Secondary => "secondary",
            BadgeVariant::Destructive => "destructive",
            BadgeVariant::Success => "success",
            BadgeVariant::Warning => "warning",
            BadgeVariant::Info => "info",
            BadgeVariant::Outline => "outline",
        }
    }
}

/// Surface fill treatment for [`Badge`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum BadgeStyle {
    #[default]
    Solid,
    Soft,
    Outline,
}

impl BadgeStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Soft => "soft",
            Self::Outline => "outline",
        }
    }
}

/// Size preset for [`Badge`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum BadgeSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl BadgeSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// The props for the [`Badge`] component.
#[derive(Props, Clone, PartialEq)]
pub struct BadgeProps {
    #[props(default)]
    pub variant: BadgeVariant,
    /// Surface style (`Solid`, `Soft`, or `Outline`). Defaults to `Solid`.
    #[props(default)]
    pub surface: BadgeStyle,
    /// Size preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: BadgeSize,
    /// Show a leading status dot indicator.
    #[props(default = false)]
    pub dot: bool,
    /// Pulse-animate the leading dot (e.g. live stream / active status).
    #[props(default = false)]
    pub pulse: bool,
    /// Show a dismiss/remove button (`×`) for filter chips and tags.
    #[props(default = false)]
    pub removable: bool,
    /// Callback fired when the remove button is clicked.
    #[props(default)]
    pub on_remove: Callback<()>,
    /// Additional attributes to extend the badge element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the badge element.
    pub children: Element,
}

#[component]
pub fn Badge(props: BadgeProps) -> Element {
    let base = attributes!(span {
        class: Styles::dx_badge,
        "data-style": props.variant.class(),
        "data-surface": props.surface.as_str(),
        "data-size": props.size.as_str(),
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        span { ..merged,
            if props.dot {
                span {
                    class: Styles::dx_badge_dot,
                    "data-pulse": props.pulse.then_some("true"),
                    aria_hidden: "true",
                }
            }
            {props.children}
            if props.removable {
                button {
                    r#type: "button",
                    class: Styles::dx_badge_remove,
                    aria_label: "Remove",
                    onclick: move |_| props.on_remove.call(()),
                    X { size: "11px" }
                }
            }
        }
    }
}

#[component]
pub fn VerifiedIcon() -> Element {
    rsx! {
        BadgeCheck {
            size: "12px",
        }
    }
}
