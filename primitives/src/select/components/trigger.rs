//! Trigger component implementation.

use dioxus_core::prelude::*;

use super::super::context::SelectContext;
use crate::data_flag;

/// The props for the [`Trigger`] component
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional attributes for the trigger button
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children to render inside the trigger
    pub children: Element,
}

/// # Trigger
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
///
///
/// ## Styling
///
/// The [`Trigger`] component defines a span with a `data-placeholder` attribute if a placeholder is set.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<SelectContext>();
    let open = ctx.selectable.open;

    rsx! {
        button {
            // Standard HTML attributes
            disabled: (ctx.selectable.disabled)(),
            type: "button",

            onclick: move |_| {
                ctx.set_open(!open());
            },
            onkeydown: move |event| {
                match event.key() {
                    Key::Named(NamedKey::ArrowUp) => {
                        ctx.set_open(true);
                        ctx.selectable
                            .initial_focus
                            .set(ctx.selectable.collection.last_available_index());
                        event.prevent_default();
                        event.stop_propagation();
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        ctx.set_open(true);
                        ctx.selectable
                            .initial_focus
                            .set(ctx.selectable.collection.first_available_index());
                        event.prevent_default();
                        event.stop_propagation();
                    }
                    _ => {}
                }
            },

            // ARIA attributes
            aria_haspopup: "listbox",
            aria_expanded: open(),
            aria_controls: ctx.selectable.list_id,

            // Pass through other attributes
            ..props.attributes,

            // Render children (options)
            {props.children}
        }
    }
}

/// The props for the [`Icon`] component.
#[derive(Props, Clone, PartialEq)]
pub struct IconProps {
    /// Additional attributes for the icon wrapper span.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Icon content (e.g., chevron svg or glyph).
    #[props(default)]
    pub children: Element,
}

/// Decorative icon indicator inside a [`Trigger`], reflecting open and disabled state.
#[component]
pub fn Icon(props: IconProps) -> Element {
    let ctx = use_context::<SelectContext>();
    let is_open = (ctx.selectable.open)();
    let is_disabled = (ctx.selectable.disabled)();

    rsx! {
        span {
            aria_hidden: "true",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            "data-disabled": data_flag(is_disabled),
            ..props.attributes,
            {props.children}
        }
    }
}
