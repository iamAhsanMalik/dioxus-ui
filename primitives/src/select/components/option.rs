//! Item and ItemIndicator component implementations.

use crate::{
    collection::{collection_item, use_item},
    listbox::{ListboxContext, ListboxItemIndicator},
    selectable::{
        pointer_select_cancel, pointer_select_commit, pointer_select_start, use_selectable_option,
        RcPartialEqValue, SelectableOptionConfig,
    },
};
use dioxus_core::prelude::*;

use super::super::context::SelectContext;

/// The props for the [`Item`] component
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps<T: Clone + PartialEq + 'static> {
    /// The value of the option
    pub value: ReadSignal<T>,

    /// The text value of the option used for typeahead search
    #[props(default)]
    pub text_value: ReadSignal<Option<String>>,

    /// Whether the option is disabled
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Optional ID for the option
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// The index of the option in the list. This is used to define the focus order for keyboard navigation.
    pub index: ReadSignal<usize>,

    /// Optional label for the option (for accessibility)
    #[props(default)]
    pub aria_label: Option<String>,

    /// Optional description role for the option (for accessibility)
    #[props(default)]
    pub aria_roledescription: Option<String>,

    /// Additional attributes for the option element
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children to render inside the option
    pub children: Element,
}

/// # Item
///
/// An individual selectable option within a [`Popup`](super::list::Popup) component. Each option represents
/// a value that can be selected.
///
/// ## Value vs Text Value
///
/// - **`value`**: The programmatic value (e.g., `"apple"`, `"user_123"`) used internally
/// - **`text_value`**: The text value (e.g., `"Apple"`, `"John Doe"`) used for typeahead search and displayed in the [`Value`](super::value::Value)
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
pub fn Item<T: PartialEq + Clone + 'static>(props: ItemProps<T>) -> Element {
    let index = props.index;

    let mut ctx: SelectContext = use_context();
    let option = use_selectable_option(
        ctx.selectable,
        SelectableOptionConfig {
            id: props.id,
            index,
            value: props.value,
            text_value: props.text_value,
            option_disabled: props.disabled,
            component_name: "Item",
        },
    );

    let item = use_item(
        collection_item(ctx.selectable.collection, props.index)
            .key(move || Some(option.id.cloned()))
            .disabled(move || option.disabled.cloned())
            .selected(move || (option.selected)()),
    );
    let onmounted = item.onmounted();

    let render = use_context::<ListboxContext>().render;

    rsx! {
        if render() {
            div {
                role: "option",
                id: option.id,
                tabindex: if (option.focused)() { "0" } else { "-1" },
                onmounted,

                aria_selected: (option.selected)(),
                aria_disabled: (option.disabled)(),
                aria_label: props.aria_label.clone(),
                aria_roledescription: props.aria_roledescription.clone(),
                "data-disabled": (option.disabled)(),
                "data-highlighted": (option.focused)(),

                onpointerdown: move |event| {
                    pointer_select_start(&event, (option.disabled)(), option.down_pos);
                },
                onpointerup: move |event| {
                    if pointer_select_commit(&event, (option.disabled)(), option.down_pos) {
                        ctx.selectable.select_value(RcPartialEqValue::new(option.value.cloned()));
                    }
                },
                onpointercancel: move |_| {
                    pointer_select_cancel(option.down_pos);
                },
                onblur: move |_| {
                    if (option.focused)() {
                        ctx.selectable.collection.clear_focus();
                    }
                },

                ..props.attributes,
                {props.children}
            }
        }
    }
}

/// The props for the [`ItemIndicator`] component
#[derive(Props, Clone, PartialEq)]
pub struct ItemIndicatorProps {
    /// The children to render inside the indicator
    pub children: Element,
}

/// # ItemIndicator
///
/// The `ItemIndicator` component is used to render an indicator for a selected item within a [`Popup`](super::list::Popup). The
/// children will only be rendered if the option is selected.
///
/// This must be used inside a [`Item`] component.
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
pub fn ItemIndicator(props: ItemIndicatorProps) -> Element {
    rsx! {
        ListboxItemIndicator {
            {props.children}
        }
    }
}
