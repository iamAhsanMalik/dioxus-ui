//! Defines the [`Root`] component, which maintains a specific aspect ratio for its children.

use dioxus_core::prelude::*;

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// The desired ratio. E.g. 16.0 / 9.0
    #[props(default = 1.0)]
    pub ratio: f64,

    /// Additional attributes to apply to the aspect ratio container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children to render inside the aspect ratio container.
    pub children: Element,
}

/// # Root
///
/// A component that maintains a specific aspect ratio for its children.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::AspectRatio;
/// fn App() -> Element {
///     rsx! {
///         AspectRatio::Root { ratio: 16.0 / 9.0,
///             div { style: "background-color: lightblue; width: 100%; height: 100%;",
///                 "This div maintains a 16:9 aspect ratio."
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let safe_ratio = if props.ratio <= 0.0 || !props.ratio.is_finite() {
        1.0
    } else {
        props.ratio
    };
    let ratio = 100.0 / safe_ratio;

    rsx! {
        div {
            style: "position: relative; width: 100%; padding-bottom: {ratio}%;",
            div {
                style: "position: absolute; inset: 0;",
                ..props.attributes,

                {props.children}
            }
        }
    }
}
