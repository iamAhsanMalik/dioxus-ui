//! Headless keyboard shortcut indicator primitive (`Kbd::Root`, `Kbd::Group`).

use dioxus_core::prelude::*;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Additional HTML attributes applied to the `<kbd>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Key label content (for example `"Ctrl"`, `"⌘"`, `"K"`).
    pub children: Element,
}

/// Semantic `<kbd>` element representing a single keyboard key.
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Kbd;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Kbd::Group {
///             Kbd::Root { "⌘" }
///             Kbd::Root { "K" }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        kbd {
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional HTML attributes applied to the outer grouping `<kbd>` container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child [`Root`] keycaps forming a shortcut chord.
    pub children: Element,
}

/// Groups multiple [`Root`] keys into a single keyboard shortcut chord.
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! {
        kbd {
            "data-kbd-group": "",
            ..props.attributes,
            {props.children}
        }
    }
}
