//! Value component implementation.

use dioxus_core::prelude::*;

use super::super::context::SelectContext;

/// The props for the [`Value`] component
#[derive(Props, Clone, PartialEq)]
pub struct ValueProps {
    /// Optional placeholder text shown when no option is selected.
    #[props(default = ReadSignal::new(Signal::new(String::from("Select an option"))))]
    pub placeholder: ReadSignal<String>,

    /// Additional attributes for the value element
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// # Value
///
/// The trigger button for the [`Root`](super::select::Root) component which controls if the [`Popup`](super::list::Popup) is rendered.
///
/// This must be used inside a [`Root`](super::select::Root) component.
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Select;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Select::Root::<String> {
///             Select::Trigger {
///                 aria_label: "Select Trigger",
///                 width: "12rem",
///                 Select::Value { placeholder: "Select a fruit..." }
///             }
///             Select::Popup {
///                 aria_label: "Select Demo",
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
///
///
/// ## Styling
///
/// The [`Value`] component defines a span with a `data-placeholder` attribute if a placeholder is set.
#[component]
pub fn Value(props: ValueProps) -> Element {
    let ctx = use_context::<SelectContext>();

    let is_empty = move || ctx.selectable.is_empty();
    let display_value = ctx
        .selectable
        .selected_text()
        .unwrap_or_else(|| props.placeholder.cloned());

    rsx! {
        // Add placeholder option if needed
        span {
            "data-placeholder": is_empty(),
            ..props.attributes,
            {display_value}
        }
    }
}
