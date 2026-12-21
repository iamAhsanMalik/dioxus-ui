//! Defines the [`Root`] component and its sub-components.

use std::collections::HashMap;

use crate::{
    collection::{
        collection_item, use_collection_provider_with, use_item, CollectionOptions, CollectionState,
    },
    use_controlled, use_effect_with_cleanup,
};
use dioxus_core::prelude::*;

#[derive(Clone, Copy)]
struct RadioGroupCtx {
    // State
    disabled: ReadSignal<bool>,
    value: Memo<String>,
    set_value: Callback<String>,

    // Keyboard nav data
    // A map of tabindex -> value in the enabled radio items
    values: Signal<HashMap<usize, String>>,
    focus: CollectionState,

    horizontal: ReadSignal<bool>,
}

impl RadioGroupCtx {
    /// Set the currently focused radio item.
    ///
    /// This should be used by `focus`/`focusout` event only to start tracking focus.
    fn set_focus(&mut self, id: Option<usize>) {
        self.focus.set_focus(id);
    }

    /// Set the value of the radio group.
    fn set_value(&mut self, value: String) {
        let current_value = self.value.peek();
        if *current_value == value {
            return; // No change, do nothing
        }
        self.set_value.call(value);
    }

    fn focus_next(&mut self) {
        self.focus.focus_next();
        self.select_focused_value();
    }

    fn focus_prev(&mut self) {
        self.focus.focus_prev();
        self.select_focused_value();
    }

    fn select_focused_value(&mut self) {
        if let Some(current_focus) = self.focus.focused_index() {
            let value = { self.values.read().get(&current_focus).cloned() };
            if let Some(value) = value {
                self.set_value(value.clone());
            }
        }
    }

    fn focus_start(&mut self) {
        self.focus.focus_first();
        self.select_focused_value();
    }

    fn focus_end(&mut self) {
        self.focus.focus_last();
        self.select_focused_value();
    }
}

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// The controlled value of the selected radio item.
    pub value: ReadSignal<Option<String>>,

    /// The default selected value when uncontrolled.
    #[props(default)]
    pub default_value: String,

    /// Callback fired when the selected value changes.
    #[props(default)]
    pub on_value_change: Callback<String>,

    /// Whether the radio group is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Whether the radio group is required in a form.
    #[props(default)]
    pub required: ReadSignal<bool>,

    /// The name attribute for form submission.
    #[props(default)]
    pub name: ReadSignal<String>,

    /// Whether the radio group is horizontal.
    #[props(default)]
    pub horizontal: ReadSignal<bool>,

    /// Whether focus should loop around when reaching the end.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,

    /// Additional attributes to apply to the radio group element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the radio group component.
    pub children: Element,
}

/// # Root
///
/// The `Root` component is a container for a group of [`Item`] components that allows users to select a single option from a list of choices.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::RadioGroup;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         RadioGroup::Root {
///             RadioGroup::Item {
///                 value: "option1".to_string(),
///                 index: 0usize,
///                 "Blue"
///             }
///             RadioGroup::Item {
///                 value: "option2".to_string(),
///                 index: 1usize,
///                 "Red"
///             }
///             RadioGroup::Item {
///                 value: "option3".to_string(),
///                 index: 2usize,
///                 disabled: true,
///                 "Green"
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Root`] component defines the following data attributes you can use to control styling:
/// - `data-orientation`: Indicates the orientation of the radio group. Values are `horizontal` or `vertical`.
/// - `data-disabled`: Indicates if the radio group is disabled. Values are `true` or `false`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (value, set_value) =
        use_controlled(props.value, props.default_value, props.on_value_change);

    // Native radio-group semantics: when nothing is selected, every radio stays
    // in the tab order until one is focused or checked.
    let focus = use_collection_provider_with(
        props.roving_loop,
        CollectionOptions {
            tabbable_when_empty: true,
        },
    );
    let mut ctx = use_context_provider(|| RadioGroupCtx {
        value,
        set_value,
        disabled: props.disabled,

        values: Signal::new(Default::default()),
        focus,
        horizontal: props.horizontal,
    });
    let field_name = (props.name)();

    rsx! {
        div {
            role: "radiogroup",
            "data-orientation": if (props.horizontal)() { "horizontal" } else { "vertical" },
            "data-disabled": (props.disabled)(),
            aria_required: props.required,

            onfocusout: move |_| ctx.set_focus(None),
            ..props.attributes,

            if !field_name.is_empty() {
                input {
                    r#type: "hidden",
                    name: "{field_name}",
                    value: value(),
                    disabled: (props.disabled)(),
                }
            }
            {props.children}
        }
    }
}

/// The props for the [`Item`] component
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// The value of the radio item. This will be passed to [`RootProps::on_value_change`] when selected.
    pub value: ReadSignal<String>,
    /// The index of the radio item within the [`Root`]. This is used to order the items for keyboard navigation.
    pub index: ReadSignal<usize>,

    /// Whether the radio item is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Optional ID for the radio item element.
    pub id: Option<String>,
    /// Optional class for the radio item element.
    pub class: Option<String>,

    /// Additional attributes to apply to the radio item element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the radio item component.
    pub children: Element,
}

/// # Item
///
/// The `Item` component represents a single radio button within a [`Root`]. Only one radio item can be selected at a time within a group.
///
/// This must be used inside a [`Root`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::RadioGroup;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         RadioGroup::Root {
///             RadioGroup::Item {
///                 value: "option1".to_string(),
///                 index: 0usize,
///                 "Blue"
///             }
///             RadioGroup::Item {
///                 value: "option2".to_string(),
///                 index: 1usize,
///                 "Red"
///             }
///             RadioGroup::Item {
///                 value: "option3".to_string(),
///                 index: 2usize,
///                 disabled: true,
///                 "Green"
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Item`] component defines the following data attributes you can use to control styling:
/// - `data-state`: Indicates the state of the radio item. Values are `checked` or `unchecked`.
/// - `data-disabled`: Indicates if the radio item is disabled. Values are `true` or `false`.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx: RadioGroupCtx = use_context();
    let disabled = move || (ctx.disabled)() || (props.disabled)();

    use_effect_with_cleanup(move || {
        let index = (props.index)();
        if disabled() {
            ctx.values.write().remove(&index);
        } else {
            ctx.values.write().insert(index, (props.value)());
        }
        move || {
            ctx.values.write().remove(&index);
        }
    });

    let value = (props.value)().clone();
    let checked = use_memo(move || (ctx.value)() == value);

    let item = use_item(
        collection_item(ctx.focus, props.index)
            .disabled(disabled)
            .selected(move || checked.cloned()),
    );
    let tab_index = item.tabindex;
    let onmounted = item.onmounted();

    rsx! {
        button {
            role: "radio",
            id: props.id,
            class: props.class,
            tabindex: tab_index,
            type: "button",

            aria_checked: checked,
            "data-state": if checked() { "checked" } else { "unchecked" },
            "data-disabled": disabled(),
            disabled: disabled(),

            onclick: move |_| {
                let value = (props.value)().clone();
                ctx.set_value(value);
            },

            onmounted,
            onfocus: move |_| ctx.set_focus(Some((props.index)())),

            onkeydown: move |event: Event<KeyboardData>| {
                let key = event.key();
                let horizontal = (ctx.horizontal)();
                let mut prevent_default = true;
                match key {
                    Key::Named(NamedKey::ArrowUp) if !horizontal => ctx.focus_prev(),
                    Key::Named(NamedKey::ArrowDown) if !horizontal => ctx.focus_next(),
                    Key::Named(NamedKey::ArrowLeft) if horizontal => ctx.focus_prev(),
                    Key::Named(NamedKey::ArrowRight) if horizontal => ctx.focus_next(),
                    Key::Named(NamedKey::Home) => ctx.focus_start(),
                    Key::Named(NamedKey::End) => ctx.focus_end(),
                    _ => prevent_default = false,
                };
                if prevent_default {
                    event.prevent_default();
                }
            },
            ..props.attributes,

            {props.children}
        }
    }
}
