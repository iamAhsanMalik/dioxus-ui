//! Headless `List` primitive (`Root`, `Search`, `Content`, `Section`, `SectionHeader`,
//! `SectionFooter`, `Item`, `Empty`) with case-insensitive filtering, keyboard
//! selection, and WAI-ARIA `listbox`/`option`/`group` semantics.

use std::rc::Rc;

use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

/// Return `true` if `query` (trimmed, case-insensitive) matches `haystack`.
pub fn matches_list_query(query: &str, haystack: &str) -> bool {
    let q = query.trim();
    if q.is_empty() {
        return true;
    }
    haystack.to_lowercase().contains(&q.to_lowercase())
}

#[derive(Clone)]
struct ListItemEntry {
    value: String,
    haystack: String,
    disabled: bool,
    node: Rc<MountedData>,
}

#[derive(Clone, Copy)]
struct ListContext {
    query: Signal<String>,
    selected: Signal<Option<String>>,
    focused: Signal<Option<String>>,
    on_select: Option<Callback<String>>,
    item_refs: Signal<Vec<ListItemEntry>>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Initial selected item value.
    #[props(default)]
    pub default_value: Option<String>,
    /// Initial search filter text.
    #[props(default)]
    pub default_query: String,
    /// Callback invoked whenever an item is selected.
    #[props(default)]
    pub on_select: Option<Callback<String>>,
    /// Extra attributes merged onto the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Search input and list content.
    pub children: Element,
}

/// Root sectioned, searchable list provider.
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::List;
///
/// fn app() -> Element {
///     rsx! {
///         List::Root {
///             List::Search {}
///             List::Content {
///                 List::Section {
///                     id: "recent".to_string(),
///                     List::SectionHeader { "Recent" }
///                     List::Item { value: "main.rs".to_string(), "main.rs" }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let query = use_signal(move || props.default_query.clone());
    let default_selected = props.default_value.clone();
    let default_focused = props.default_value.clone();
    let selected = use_signal(move || default_selected.clone());
    let focused = use_signal(move || default_focused.clone());
    let item_refs = use_signal(Vec::new);

    use_context_provider(move || ListContext {
        query,
        selected,
        focused,
        on_select: props.on_select,
        item_refs,
    });

    rsx! {
        div {
            "data-list": "",
            "data-query": "{query()}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Search`].
#[derive(Props, Clone, PartialEq)]
pub struct SearchProps {
    /// Placeholder text.
    #[props(default = "Filter items...".to_string())]
    pub placeholder: String,
    /// Accessible label for the search box.
    #[props(default = "Filter list".to_string())]
    pub aria_label: String,
    /// Extra attributes merged onto the search input.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Search input that filters [`Item`] entries by value and keywords.
#[component]
pub fn Search(props: SearchProps) -> Element {
    let mut ctx = use_context::<ListContext>();

    rsx! {
        input {
            r#type: "search",
            role: "searchbox",
            aria_label: "{props.aria_label}",
            placeholder: "{props.placeholder}",
            value: "{(ctx.query)()}",
            "data-list-search": "",
            oninput: move |evt| ctx.query.set(evt.value()),
            ..props.attributes,
        }
    }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Accessible label for the `listbox`.
    #[props(default = "List items".to_string())]
    pub aria_label: String,
    /// Extra attributes merged onto the listbox container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Sections or items.
    pub children: Element,
}

/// Accessible `listbox` body containing [`Section`] or [`Item`] elements.
#[component]
pub fn Content(props: ContentProps) -> Element {
    rsx! {
        div {
            role: "listbox",
            aria_label: "{props.aria_label}",
            "data-list-content": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Section`].
#[derive(Props, Clone, PartialEq)]
pub struct SectionProps {
    /// Unique section identifier.
    pub id: String,
    /// Extra attributes merged onto the section group.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header, items, and optional footer.
    pub children: Element,
}

/// Grouped section inside [`Content`].
#[component]
pub fn Section(props: SectionProps) -> Element {
    rsx! {
        div {
            role: "group",
            "data-list-section": "{props.id}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`SectionHeader`].
#[derive(Props, Clone, PartialEq)]
pub struct SectionHeaderProps {
    /// Extra attributes merged onto the header.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Section title text.
    pub children: Element,
}

/// Sticky-friendly header label for a [`Section`].
#[component]
pub fn SectionHeader(props: SectionHeaderProps) -> Element {
    rsx! {
        div {
            role: "presentation",
            "data-list-section-header": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`SectionFooter`].
#[derive(Props, Clone, PartialEq)]
pub struct SectionFooterProps {
    /// Extra attributes merged onto the footer.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Section summary or helper text.
    pub children: Element,
}

/// Footer note for a [`Section`].
#[component]
pub fn SectionFooter(props: SectionFooterProps) -> Element {
    rsx! {
        div {
            role: "presentation",
            "data-list-section-footer": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Unique item value emitted on selection.
    pub value: String,
    /// Additional searchable text matched by [`Search`].
    #[props(default)]
    pub keywords: String,
    /// Disable selection for this item.
    #[props(default)]
    pub disabled: bool,
    /// Extra attributes merged onto the option element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label content.
    pub children: Element,
}

/// Selectable list option filtered automatically by [`Search`].
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx = use_context::<ListContext>();
    let haystack = format!("{} {}", props.value, props.keywords);
    if !matches_list_query(&(ctx.query)(), &haystack) {
        return rsx! {};
    }

    let is_selected = (ctx.selected)().as_deref() == Some(props.value.as_str());
    let current_query = (ctx.query)();
    let active_value = (ctx.focused)().or_else(|| {
        ctx.item_refs
            .read()
            .iter()
            .find(|e| !e.disabled && matches_list_query(&current_query, &e.haystack))
            .map(|e| e.value.clone())
    });
    let is_tab_stop = !props.disabled
        && active_value
            .as_deref()
            .map(|v| v == props.value.as_str())
            .unwrap_or(true);
    let val_mount = props.value.clone();
    let haystack_mount = haystack.clone();
    let val_focus = props.value.clone();
    let val_click = props.value.clone();
    let val_key = props.value.clone();
    let disabled = props.disabled;

    let val_drop = props.value.clone();
    let mut item_refs_drop = ctx.item_refs;
    use_drop(move || {
        item_refs_drop.write().retain(|e| e.value != val_drop);
    });

    rsx! {
        div {
            role: "option",
            tabindex: if is_tab_stop { "0" } else { "-1" },
            aria_selected: is_selected.to_string(),
            aria_disabled: disabled.to_string(),
            "data-list-item": "{props.value}",
            "data-state": if is_selected { "selected" } else { "unselected" },
            "data-disabled": disabled.to_string(),
            onmounted: move |evt| {
                let mut refs = ctx.item_refs.write();
                if let Some(entry) = refs.iter_mut().find(|e| e.value == val_mount) {
                    entry.haystack = haystack_mount.clone();
                    entry.disabled = disabled;
                    entry.node = evt.data();
                } else {
                    refs.push(ListItemEntry {
                        value: val_mount.clone(),
                        haystack: haystack_mount.clone(),
                        disabled,
                        node: evt.data(),
                    });
                }
                if !disabled && ctx.focused.peek().is_none() {
                    ctx.focused.set(Some(val_mount.clone()));
                }
            },
            onfocus: move |_| {
                if !disabled {
                    ctx.focused.set(Some(val_focus.clone()));
                }
            },
            onclick: move |_| {
                if !disabled {
                    ctx.focused.set(Some(val_click.clone()));
                    ctx.selected.set(Some(val_click.clone()));
                    if let Some(cb) = ctx.on_select {
                        cb.call(val_click.clone());
                    }
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if disabled {
                    return;
                }
                let key = evt.key();
                if matches!(
                    key,
                    Key::Named(
                        NamedKey::ArrowDown
                            | NamedKey::ArrowUp
                            | NamedKey::Home
                            | NamedKey::End
                    )
                ) {
                    let current_query = (ctx.query)();
                    let visible: Vec<(String, Rc<MountedData>)> = ctx
                        .item_refs
                        .read()
                        .iter()
                        .filter(|e| !e.disabled && matches_list_query(&current_query, &e.haystack))
                        .map(|e| (e.value.clone(), e.node.clone()))
                        .collect();
                    if let Some(pos) = visible.iter().position(|(v, _)| v == &val_key) {
                        evt.prevent_default();
                        let next_idx = match key {
                            Key::Named(NamedKey::ArrowDown) => (pos + 1) % visible.len(),
                            Key::Named(NamedKey::ArrowUp) => {
                                (pos + visible.len() - 1) % visible.len()
                            }
                            Key::Named(NamedKey::Home) => 0,
                            Key::Named(NamedKey::End) => visible.len() - 1,
                            _ => return,
                        };
                        let (next_val, next_md) = visible[next_idx].clone();
                        ctx.focused.set(Some(next_val));
                        spawn(async move {
                            let _ = next_md.set_focus(true).await;
                        });
                    }
                    return;
                }
                let is_activate = matches!(key, Key::Named(NamedKey::Enter))
                    || matches!(key, Key::Character(ref s) if s == " ");
                if is_activate {
                    evt.prevent_default();
                    ctx.focused.set(Some(val_key.clone()));
                    ctx.selected.set(Some(val_key.clone()));
                    if let Some(cb) = ctx.on_select {
                        cb.call(val_key.clone());
                    }
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Empty`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyProps {
    /// Extra attributes merged onto the empty state container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Empty state message.
    pub children: Element,
}

/// Status container for empty-state messaging inside [`Root`].
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    rsx! {
        div {
            role: "status",
            "data-list-empty": "",
            ..props.attributes,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_query_matching_is_case_insensitive_and_handles_empty() {
        assert!(matches_list_query("", "anything"));
        assert!(matches_list_query("   ", "anything"));
        assert!(matches_list_query("RUST", "Cargo.toml rust workspace"));
        assert!(!matches_list_query("python", "Cargo.toml rust workspace"));
    }
}
