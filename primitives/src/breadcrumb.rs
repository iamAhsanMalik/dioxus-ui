//! Headless breadcrumb navigation primitive (`Breadcrumb::Root`, `List`, `Item`, `Link`, `Page`,
//! `Separator`, `Ellipsis`).

use dioxus_core::prelude::*;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Accessible label for the `<nav>` landmark. Defaults to `"Breadcrumb"`.
    #[props(default = "Breadcrumb".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the `<nav>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child elements, typically [`List`].
    pub children: Element,
}

/// WAI-ARIA breadcrumb navigation landmark (`<nav aria-label="Breadcrumb">`).
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Breadcrumb;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Breadcrumb::Root {
///             Breadcrumb::List {
///                 Breadcrumb::Item {
///                     Breadcrumb::Link { href: "/", "Home" }
///                 }
///                 Breadcrumb::Separator {}
///                 Breadcrumb::Item {
///                     Breadcrumb::Page { "Settings" }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        nav {
            aria_label: "{props.aria_label}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Additional HTML attributes applied to the `<ol>` list.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Breadcrumb items and separators.
    pub children: Element,
}

/// Ordered list container (`<ol>`) for breadcrumb items.
#[component]
pub fn List(props: ListProps) -> Element {
    rsx! {
        ol {
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Additional HTML attributes applied to the `<li>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Item content such as [`Link`], [`Page`], or [`Ellipsis`].
    pub children: Element,
}

/// Single breadcrumb entry (`<li>`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    rsx! {
        li {
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Link`].
#[derive(Props, Clone, PartialEq)]
pub struct LinkProps {
    /// Destination URL for the breadcrumb link.
    #[props(default)]
    pub href: Option<String>,

    /// Additional HTML attributes applied to the `<a>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Link label content.
    pub children: Element,
}

/// Interactive anchor element (`<a>`) inside a breadcrumb [`Item`].
#[component]
pub fn Link(props: LinkProps) -> Element {
    rsx! {
        a {
            href: props.href,
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Page`].
#[derive(Props, Clone, PartialEq)]
pub struct PageProps {
    /// Additional HTML attributes applied to the current-page span.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Current page label.
    pub children: Element,
}

/// Non-interactive current page indicator (`aria-current="page"`).
#[component]
pub fn Page(props: PageProps) -> Element {
    rsx! {
        span {
            role: "link",
            aria_disabled: "true",
            aria_current: "page",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes applied to the decorative separator `<li>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom separator content (defaults to `"/"`).
    #[props(default)]
    pub children: Element,
}

/// Decorative breadcrumb separator (`role="presentation"`, `aria-hidden="true"`).
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    let has_children = props.children != VNode::empty();
    rsx! {
        li {
            role: "presentation",
            aria_hidden: "true",
            ..props.attributes,
            if has_children {
                {props.children}
            } else {
                "/"
            }
        }
    }
}

/// Props for [`Ellipsis`].
#[derive(Props, Clone, PartialEq)]
pub struct EllipsisProps {
    /// Accessible label for collapsed breadcrumb segments.
    #[props(default = "More pages".to_string())]
    pub label: String,

    /// Optional click handler; when provided, renders an interactive `<button>` so users can expand collapsed items.
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,

    /// Additional HTML attributes applied to the ellipsis element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom ellipsis glyph (defaults to `"..."`).
    #[props(default)]
    pub children: Element,
}

/// Collapsed breadcrumb indicator (`...`) for truncated hierarchies.
#[component]
pub fn Ellipsis(props: EllipsisProps) -> Element {
    let has_children = props.children != VNode::empty();
    if let Some(on_click) = props.on_click {
        rsx! {
            button {
                r#type: "button",
                aria_label: props.label,
                "data-interactive": "true",
                onclick: move |evt| on_click.call(evt),
                ..props.attributes,
                if has_children {
                    {props.children}
                } else {
                    "..."
                }
            }
        }
    } else {
        rsx! {
            span {
                role: "presentation",
                aria_hidden: "true",
                ..props.attributes,
                if has_children {
                    {props.children}
                } else {
                    "..."
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breadcrumb_ellipsis_renders_button_when_interactive() {
        #[component]
        fn Demo() -> Element {
            rsx! {
                Root {
                    List {
                        Item {
                            Ellipsis {
                                label: "Show hidden segments".to_string(),
                                on_click: move |_| {},
                            }
                        }
                    }
                }
            }
        }

        let mut dom = VirtualDom::new(Demo);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("<button"));
        assert!(html.contains("Show hidden segments"));
        assert!(html.contains(r#"data-interactive="true""#));
    }
}
