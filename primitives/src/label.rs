//! Defines the [`Root`] component

use dioxus_core::prelude::*;

/// The props for the [`Root`] component
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// The id of the element that this label is associated with
    pub html_for: ReadSignal<String>,

    /// Additional attributes to apply to the label element
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the label element
    pub children: Element,
}

/// # Root
///
/// The `Root` component is used to create a label for form elements. It must be associated with an element using the [`RootProps::html_for`] attribute.
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Label;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Label::Root {
///             html_for: "name",
///             "Name"
///         }
///
///         input {
///             id: "name",
///             placeholder: "Enter your name",
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    // TODO: (?) the Radix primitive prevents selection on double click (but not intentional highlighting)
    rsx! {
        label {
            for: props.html_for,
            ..props.attributes,

            {props.children}
        }
    }
}
