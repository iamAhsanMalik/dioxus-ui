//! Group and GroupLabel component implementations.

use crate::{listbox::ListboxContext, use_effect, use_id_or, use_unique_id};
use dioxus_core::prelude::*;

use super::super::context::{SelectContext, SelectGroupContext};

/// The props for the [`Group`] component
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Whether the group is disabled
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Optional ID for the group
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Additional attributes for the group
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children to render inside the group
    pub children: Element,
}

/// # Group
///
/// The `Group` component is used to group related options within a [`Popup`](super::list::Popup). It provides a way to organize options into logical sections.
///
/// This must be used inside a [`Popup`](super::list::Popup) component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Select;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Select::Root::<String> {
///             Select::Trigger {
///                 aria_label: "Root Trigger",
///                 width: "12rem",
///                 Select::Value { placeholder: "Root a fruit..." }
///             }
///             Select::Popup {
///                 aria_label: "Root Demo",
///                 Select::Group {
///                     Select::GroupLabel { "Fruits" }
///                     Select::Item::<String> {
///                         index: 0usize,
///                         value: "apple",
///                         "Apple"
///                         Select::ItemIndicator { "✔️" }
///                     }
///                     Select::Item::<String> {
///                         index: 1usize,
///                         value: "banana",
///                         "Banana"
///                         Select::ItemIndicator { "✔️" }
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Group(props: GroupProps) -> Element {
    let ctx = use_context::<SelectContext>();
    let disabled = ctx.selectable.disabled.cloned() || props.disabled.cloned();

    let labeled_by = use_signal(|| None);

    use_context_provider(|| SelectGroupContext { labeled_by });
    let render = use_context::<ListboxContext>().render;

    rsx! {
        if render() {
            div {
                role: "group",

                // ARIA attributes
                aria_disabled: disabled,
                aria_labelledby: labeled_by,

                ..props.attributes,
                {props.children}
            }
        } else {
            // If we are not rendering, still render the children components
            {props.children}
        }
    }
}

/// The props for the [`GroupLabel`] component
#[derive(Props, Clone, PartialEq)]
pub struct GroupLabelProps {
    /// Optional ID for the label
    pub id: ReadSignal<Option<String>>,

    /// Additional attributes for the label
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children to render inside the label
    pub children: Element,
}

/// # GroupLabel
///
/// The `GroupLabel` component is used to render a label for a group of options within a [`Popup`](super::list::Popup).
///
/// This must be used inside a [`Group`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Select;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Select::Root::<String> {
///             Select::Trigger {
///                 aria_label: "Root Trigger",
///                 width: "12rem",
///                 Select::Value { placeholder: "Root a fruit..." }
///             }
///             Select::Popup {
///                 aria_label: "Root Demo",
///                 Select::Group {
///                     Select::GroupLabel { "Fruits" }
///                     Select::Item::<String> {
///                         index: 0usize,
///                         value: "apple",
///                         "Apple"
///                         Select::ItemIndicator { "✔️" }
///                     }
///                     Select::Item::<String> {
///                         index: 1usize,
///                         value: "banana",
///                         "Banana"
///                         Select::ItemIndicator { "✔️" }
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn GroupLabel(props: GroupLabelProps) -> Element {
    let mut ctx: SelectGroupContext = use_context();

    let id = use_unique_id();
    let id = use_id_or(id, props.id);

    use_effect(move || {
        ctx.labeled_by.set(Some(id()));
    });

    let render = use_context::<ListboxContext>().render;

    rsx! {
        if render () {
            div {
                // Set the ID for the label
                id,
                ..props.attributes,
                {props.children}
            }
        }
    }
}
