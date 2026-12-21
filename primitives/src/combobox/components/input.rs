//! Root input component.

use dioxus_core::prelude::*;

use super::super::context::ComboboxContext;
use crate::{use_id_or, use_unique_id};

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Placeholder shown when the input is empty.
    #[props(default)]
    pub placeholder: ReadSignal<String>,

    /// Optional id for the input element.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Additional attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// The text input that opens and filters the popup list.
#[component]
pub fn Input(props: InputProps) -> Element {
    let mut ctx = use_context::<ComboboxContext>();

    let id = use_unique_id();
    let id = use_id_or(id, props.id);

    let open = ctx.selectable.open;
    let query = ctx.query;
    let set_query = ctx.set_query;

    let active_descendant = use_memo(move || {
        if !open() {
            return None;
        }
        ctx.focused_option_id()
    });

    let display_value = use_memo(move || {
        if open() {
            query.cloned()
        } else {
            ctx.selectable.selected_text().unwrap_or_default()
        }
    });

    // Keep the currently chosen label visible as placeholder when reopening
    // the popup with an empty search query so the field does not look blank.
    let active_placeholder = use_memo(move || {
        let selected = ctx.selectable.selected_text();
        let fallback = (props.placeholder)();
        resolve_input_placeholder(open(), &query(), selected.as_deref(), &fallback)
    });

    let onkeydown = move |event: KeyboardEvent| match event.key() {
        Key::Named(NamedKey::ArrowDown) => {
            if !open() {
                ctx.open_with_empty_query_and_focus_first();
            } else {
                ctx.focus_next_visible();
            }
            event.prevent_default();
            event.stop_propagation();
        }
        Key::Named(NamedKey::ArrowUp) => {
            if !open() {
                ctx.open_with_empty_query_and_focus_last();
            } else {
                ctx.focus_prev_visible();
            }
            event.prevent_default();
            event.stop_propagation();
        }
        Key::Named(NamedKey::Home) if open() => {
            ctx.focus_first_visible();
            event.prevent_default();
            event.stop_propagation();
        }
        Key::Named(NamedKey::End) if open() => {
            ctx.focus_last_visible();
            event.prevent_default();
            event.stop_propagation();
        }
        Key::Named(NamedKey::Enter) if open() => {
            ctx.select_focused();
            event.prevent_default();
            event.stop_propagation();
        }
        Key::Named(NamedKey::Escape) if open() => {
            ctx.set_open(false);
            event.prevent_default();
            event.stop_propagation();
        }
        _ => {}
    };

    rsx! {
        input {
            id,
            r#type: "text",
            value: display_value(),
            placeholder: active_placeholder(),
            autocomplete: "off",
            spellcheck: "false",
            disabled: (ctx.selectable.disabled)(),

            role: "combobox",
            aria_autocomplete: "list",
            aria_haspopup: "listbox",
            aria_expanded: open(),
            aria_controls: ctx.selectable.list_id,
            aria_activedescendant: active_descendant(),

            "data-state": if open() { "open" } else { "closed" },

            onclick: move |_| {
                if !open() {
                    set_query.call(String::new());
                    ctx.set_open(true);
                }
            },
            oninput: move |event| {
                let was_open = open();
                let value = event.value();
                let next_query = if was_open {
                    value
                } else {
                    ctx.selectable
                        .selected_text()
                        .and_then(|selected| {
                            value
                                .strip_prefix(&selected)
                                .map(ToString::to_string)
                        })
                        .unwrap_or(value)
                };
                set_query.call(next_query);
                if was_open {
                    ctx.selectable.collection.clear_focus();
                } else {
                    ctx.set_open(true);
                }
            },
            onkeydown,
            onblur: move |_| {
                if open() && !(ctx.popup_interacting)() {
                    ctx.set_open(false);
                }
            },

            ..props.attributes,
        }
    }
}

fn resolve_input_placeholder(
    open: bool,
    query: &str,
    selected: Option<&str>,
    fallback: &str,
) -> String {
    if open && query.is_empty() {
        if let Some(label) = selected.filter(|label| !label.is_empty()) {
            return label.to_string();
        }
    }
    fallback.to_string()
}

#[cfg(test)]
mod tests {
    use super::resolve_input_placeholder;

    #[test]
    fn shows_selected_label_as_placeholder_when_reopened_with_empty_query() {
        assert_eq!(
            resolve_input_placeholder(true, "", Some("SvelteKit"), "Select framework..."),
            "SvelteKit"
        );
    }

    #[test]
    fn falls_back_to_default_placeholder_when_closed_or_unselected() {
        assert_eq!(
            resolve_input_placeholder(false, "", Some("SvelteKit"), "Select framework..."),
            "Select framework..."
        );
        assert_eq!(
            resolve_input_placeholder(true, "", None, "Select framework..."),
            "Select framework..."
        );
        assert_eq!(
            resolve_input_placeholder(true, "sve", Some("SvelteKit"), "Select framework..."),
            "Select framework..."
        );
    }
}
