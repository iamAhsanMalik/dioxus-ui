//! Popup component.

use dioxus_core::prelude::*;

use super::super::context::ComboboxContext;
use crate::listbox::use_listbox_container;

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Optional id for the list element.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Additional attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Children, typically [`Item`](super::option::Item)s
    /// and an optional [`Empty`](super::empty::Empty).
    pub children: Element,
}

/// Listbox that contains the visible options.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let mut ctx = use_context::<ComboboxContext>();
    let open = ctx.selectable.open;
    let listbox = use_listbox_container(props.id, ctx.selectable);
    let render = listbox.render;

    rsx! {
        if render() {
            div {
                id: listbox.id,
                role: "listbox",
                "data-state": if open() { "open" } else { "closed" },
                onmounted: move |evt| listbox.onmounted(evt.data()),
                onpointerdown: move |_| {
                    ctx.popup_interacting.set(true);
                },
                onpointerup: move |_| {
                    ctx.popup_interacting.set(false);
                },
                onpointerleave: move |_| {
                    ctx.popup_interacting.set(false);
                },
                ..props.attributes,
                {props.children}
            }
        } else {
            // Keep children mounted so options register their values/labels while closed,
            // without letting empty wrapper/header/footer DOM nodes occupy layout space.
            div {
                hidden: true,
                aria_hidden: "true",
                style: "display: none;",
                {props.children}
            }
        }
    }
}
