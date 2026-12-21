//! Popup component implementation.

use crate::{listbox::use_listbox_container, use_effect};
use dioxus_core::prelude::*;

use super::super::context::SelectContext;

/// The props for the [`Popup`] component
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// The ID of the list for ARIA attributes
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Additional attributes for the list
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children to render inside the list
    pub children: Element,
}

/// # Popup
///
/// The dropdown list container for the [`Root`](super::select::Root) component that contains the
/// [`Item`](super::option::Item)s. The list will only be rendered when the select is open.
///
/// This must be used inside a [`Root`](super::select::Root) component.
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
pub fn Popup(props: PopupProps) -> Element {
    let mut ctx = use_context::<SelectContext>();

    let open = ctx.selectable.open;
    let mut listbox_ref: Signal<Option<std::rc::Rc<MountedData>>> = use_signal(|| None);
    let focused = move || open() && !ctx.selectable.collection.any_focused();

    use_effect(move || {
        let Some(listbox_ref) = listbox_ref() else {
            return;
        };
        if focused() {
            spawn(async move {
                _ = listbox_ref.set_focus(true);
            });
        }
    });

    let onkeydown = move |event: KeyboardEvent| {
        let key = event.key();
        let code = event.code();

        // Learn from keyboard events for adaptive matching
        if let Key::Character(actual_char) = &key {
            if let Some(actual_char) = actual_char.chars().next() {
                ctx.learn_from_keyboard_event(&code.to_string(), actual_char);
            }
        }

        let mut arrow_key_navigation = |event: KeyboardEvent| {
            // Clear the typeahead buffer
            ctx.typeahead_buffer.take();
            event.prevent_default();
            event.stop_propagation();
        };

        match key {
            Key::Character(new_text) => {
                if new_text == " " {
                    ctx.select_current_item();
                    event.prevent_default();
                    event.stop_propagation();
                    return;
                }

                ctx.add_to_typeahead_buffer(&new_text);
            }
            Key::Named(NamedKey::ArrowUp) => {
                arrow_key_navigation(event);
                ctx.selectable.collection.focus_prev();
            }
            Key::Named(NamedKey::End) => {
                arrow_key_navigation(event);
                ctx.selectable.collection.focus_last();
            }
            Key::Named(NamedKey::ArrowDown) => {
                arrow_key_navigation(event);
                ctx.selectable.collection.focus_next();
            }
            Key::Named(NamedKey::Home) => {
                arrow_key_navigation(event);
                ctx.selectable.collection.focus_first();
            }
            Key::Named(NamedKey::Enter) => {
                ctx.select_current_item();
                event.prevent_default();
                event.stop_propagation();
            }
            Key::Named(NamedKey::Escape) => {
                ctx.set_open(false);
                event.prevent_default();
                event.stop_propagation();
            }
            Key::Named(NamedKey::Tab) => {
                ctx.set_open(false);
            }
            _ => {}
        }
    };

    let mut popup_interacting = use_signal(|| false);
    let listbox = use_listbox_container(props.id, ctx.selectable);
    let render = listbox.render;

    rsx! {
        if render() {
            div {
                id: listbox.id,
                role: "listbox",
                tabindex: if focused() { "0" } else { "-1" },
                aria_multiselectable: ctx.multi(),

                // Data attributes
                "data-state": if open() { "open" } else { "closed" },

                onmounted: move |evt| {
                    let data = evt.data();
                    listbox_ref.set(Some(data.clone()));
                    listbox.onmounted(data);
                },
                onkeydown,
                onpointerdown: move |_| {
                    popup_interacting.set(true);
                },
                onpointerup: move |_| {
                    popup_interacting.set(false);
                },
                onpointerleave: move |_| {
                    popup_interacting.set(false);
                },
                onblur: move |_| {
                    if focused() && !popup_interacting() {
                        ctx.set_open(false);
                    }
                },

                ..props.attributes,
                {props.children}
            }
        } else {
            // If not rendering, return children directly so we can populate the selected list, but they should choose to not render themselves
            {props.children}
        }
    }
}
