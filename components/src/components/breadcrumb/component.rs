use dioxus::prelude::*;
use dioxus_primitives::Breadcrumb as BreadcrumbPrimitive;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/breadcrumb/style.css")]
pub struct Styles;

/// Visual variant for [`Breadcrumb()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum BreadcrumbVariant {
    /// Minimal inline breadcrumb trail (default).
    #[default]
    Default,
    /// Subtle pill highlight around links and the active page.
    Pill,
    /// Contained surface bar around the entire trail.
    Solid,
}

impl BreadcrumbVariant {
    fn as_str(self) -> &'static str {
        match self {
            BreadcrumbVariant::Default => "default",
            BreadcrumbVariant::Pill => "pill",
            BreadcrumbVariant::Solid => "solid",
        }
    }
}

/// Size preset for [`Breadcrumb()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum BreadcrumbSize {
    /// Compact trail.
    Sm,
    /// Standard trail (default).
    #[default]
    Md,
    /// Spacious trail.
    Lg,
}

impl BreadcrumbSize {
    fn as_str(self) -> &'static str {
        match self {
            BreadcrumbSize::Sm => "sm",
            BreadcrumbSize::Md => "md",
            BreadcrumbSize::Lg => "lg",
        }
    }
}

/// Props for the styled [`Breadcrumb()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbProps {
    /// Accessible navigation landmark label (defaults to `"Breadcrumb"`).
    #[props(default = "Breadcrumb".to_string())]
    pub aria_label: String,

    /// Visual style variant.
    #[props(default)]
    pub variant: BreadcrumbVariant,

    /// Size preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: BreadcrumbSize,

    /// Keep breadcrumb on a single horizontally scrollable line on small screens.
    #[props(default)]
    pub scrollable: bool,

    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Breadcrumb children (typically [`BreadcrumbList`]).
    pub children: Element,
}

#[component]
pub fn Breadcrumb(props: BreadcrumbProps) -> Element {
    let base = attributes!(nav {
        class: Styles::dx_breadcrumb,
        "data-variant": props.variant.as_str(),
        "data-size": props.size.as_str(),
        "data-scrollable": props.scrollable,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        BreadcrumbPrimitive::Root {
            aria_label: props.aria_label,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn BreadcrumbList(props: BreadcrumbPrimitive::ListProps) -> Element {
    rsx! {
        BreadcrumbPrimitive::List {
            class: Styles::dx_breadcrumb_list,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn BreadcrumbItem(props: BreadcrumbPrimitive::ItemProps) -> Element {
    rsx! {
        BreadcrumbPrimitive::Item {
            class: Styles::dx_breadcrumb_item,
            attributes: props.attributes,
            {props.children}
        }
    }
}

/// Props for [`BreadcrumbLink()`].
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbLinkProps {
    /// Link destination URL.
    #[props(default)]
    pub href: Option<String>,

    /// Optional leading icon element.
    #[props(default)]
    pub icon: Option<Element>,

    /// Optional CSS max-width for truncating long segment labels (e.g. `"10rem"`).
    #[props(default)]
    pub max_width: Option<String>,

    /// Additional attributes applied to the anchor element.
    #[props(extends = GlobalAttributes)]
    #[props(extends = a)]
    pub attributes: Vec<Attribute>,

    /// Link label content.
    pub children: Element,
}

#[component]
pub fn BreadcrumbLink(props: BreadcrumbLinkProps) -> Element {
    let label_style = props
        .max_width
        .map(|w| format!("max-width: {w};"))
        .unwrap_or_default();

    rsx! {
        BreadcrumbPrimitive::Link {
            class: Styles::dx_breadcrumb_link,
            href: props.href,
            attributes: props.attributes,
            if let Some(icon) = props.icon {
                span { class: Styles::dx_breadcrumb_icon, aria_hidden: "true", {icon} }
            }
            span { class: Styles::dx_breadcrumb_label, style: "{label_style}", {props.children} }
        }
    }
}

/// Props for [`BreadcrumbPage()`].
#[derive(Props, Clone, PartialEq)]
pub struct BreadcrumbPageProps {
    /// Optional leading icon element.
    #[props(default)]
    pub icon: Option<Element>,

    /// Optional CSS max-width for truncating long current-page titles.
    #[props(default)]
    pub max_width: Option<String>,

    /// Additional attributes applied to the page span.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Current page label.
    pub children: Element,
}

#[component]
pub fn BreadcrumbPage(props: BreadcrumbPageProps) -> Element {
    let label_style = props
        .max_width
        .map(|w| format!("max-width: {w};"))
        .unwrap_or_default();

    rsx! {
        BreadcrumbPrimitive::Page {
            class: Styles::dx_breadcrumb_page,
            attributes: props.attributes,
            if let Some(icon) = props.icon {
                span { class: Styles::dx_breadcrumb_icon, aria_hidden: "true", {icon} }
            }
            span { class: Styles::dx_breadcrumb_label, style: "{label_style}", {props.children} }
        }
    }
}

#[component]
pub fn BreadcrumbSeparator(props: BreadcrumbPrimitive::SeparatorProps) -> Element {
    rsx! {
        BreadcrumbPrimitive::Separator {
            class: Styles::dx_breadcrumb_separator,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

#[component]
pub fn BreadcrumbEllipsis(props: BreadcrumbPrimitive::EllipsisProps) -> Element {
    rsx! {
        BreadcrumbPrimitive::Ellipsis {
            class: Styles::dx_breadcrumb_ellipsis,
            label: props.label,
            on_click: props.on_click,
            attributes: props.attributes,
            children: props.children,
        }
    }
}
