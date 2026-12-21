//! Headless hierarchical tree view primitive (`TreeView::Root`, `Item`, `Trigger`, `Content`,
//! `Indicator`) with WAI-ARIA `role="tree"` / `role="treeitem"` / `role="group"` semantics and
//! zero `document::eval`.

use std::rc::Rc;

use crate::{data_flag, use_controlled};
use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

#[derive(Clone, Copy)]
struct TreeContext {
    expanded: Memo<Vec<String>>,
    set_expanded: Callback<Vec<String>>,
    selected: Memo<Vec<String>>,
    set_selected: Callback<Vec<String>>,
    multi_select: ReadSignal<bool>,
    item_refs: Signal<Vec<(String, Rc<MountedData>)>>,
}

#[derive(Clone, Copy)]
struct TreeItemContext {
    value: ReadSignal<String>,
    level: usize,
    disabled: ReadSignal<bool>,
    has_children: Signal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Accessible label for the `role="tree"` container.
    #[props(default = "Tree".to_string())]
    pub aria_label: String,

    /// Controlled list of expanded node values.
    #[props(default)]
    pub expanded: ReadSignal<Option<Vec<String>>>,

    /// Initial expanded node values when uncontrolled.
    #[props(default)]
    pub default_expanded: Vec<String>,

    /// Callback invoked when the expanded set changes.
    #[props(default)]
    pub on_expanded_change: Callback<Vec<String>>,

    /// Controlled list of selected node values.
    #[props(default)]
    pub selected: ReadSignal<Option<Vec<String>>>,

    /// Initial selected node values when uncontrolled.
    #[props(default)]
    pub default_selected: Vec<String>,

    /// Callback invoked when the selection changes.
    #[props(default)]
    pub on_selected_change: Callback<Vec<String>>,

    /// Allow selecting multiple tree items simultaneously.
    #[props(default)]
    pub multi_select: ReadSignal<bool>,

    /// Additional HTML attributes applied to the tree root.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Top-level [`Item`] nodes.
    pub children: Element,
}

/// WAI-ARIA hierarchical tree container (`role="tree"`).
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::TreeView;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         TreeView::Root {
///             default_expanded: vec!["src".to_string()],
///             TreeView::Item {
///                 value: "src".to_string(),
///                 TreeView::Trigger {
///                     TreeView::Indicator {}
///                     "src"
///                 }
///                 TreeView::Content {
///                     TreeView::Item {
///                         value: "src/main.rs".to_string(),
///                         TreeView::Trigger { "main.rs" }
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let (expanded, set_expanded) = use_controlled(
        props.expanded,
        props.default_expanded,
        props.on_expanded_change,
    );
    let (selected, set_selected) = use_controlled(
        props.selected,
        props.default_selected,
        props.on_selected_change,
    );

    let item_refs = use_signal(Vec::new);

    use_context_provider(|| TreeContext {
        expanded,
        set_expanded,
        selected,
        set_selected,
        multi_select: props.multi_select,
        item_refs,
    });

    rsx! {
        div {
            role: "tree",
            aria_label: "{props.aria_label}",
            aria_multiselectable: if (props.multi_select)() { "true" } else { "false" },
            "data-tree-root": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Unique identifier for this node within the tree.
    pub value: String,

    /// Disable selection and expansion on this node.
    #[props(default)]
    pub disabled: bool,

    /// Additional HTML attributes applied to the `role="treeitem"` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Node trigger and optional nested [`Content`].
    pub children: Element,
}

/// Single node (`role="treeitem"`) inside a [`Root`] or nested [`Content`].
#[component]
pub fn Item(props: ItemProps) -> Element {
    let tree: TreeContext = use_context();
    let parent_level = try_consume_context::<TreeItemContext>().map_or(0, |p| p.level);
    let level = parent_level + 1;
    let has_children = use_signal(|| false);

    let mut value_sig = use_signal(|| props.value.clone());
    if *value_sig.peek() != props.value {
        value_sig.set(props.value.clone());
    }
    let mut disabled_sig = use_signal(|| props.disabled);
    if *disabled_sig.peek() != props.disabled {
        disabled_sig.set(props.disabled);
    }

    use_context_provider(|| TreeItemContext {
        value: value_sig.into(),
        level,
        disabled: disabled_sig.into(),
        has_children,
    });

    let val = value_sig();
    let is_expanded = (tree.expanded)().iter().any(|v| v == &val);
    let is_selected = (tree.selected)().iter().any(|v| v == &val);
    let aria_expanded = if has_children() {
        Some(if is_expanded { "true" } else { "false" })
    } else {
        None
    };

    rsx! {
        div {
            role: "treeitem",
            aria_level: "{level}",
            aria_expanded: aria_expanded,
            aria_selected: if is_selected { "true" } else { "false" },
            aria_disabled: if props.disabled { Some("true") } else { None },
            "data-tree-item": "",
            "data-value": "{val}",
            "data-level": "{level}",
            "data-expanded": data_flag(is_expanded),
            "data-selected": data_flag(is_selected),
            "data-disabled": data_flag(props.disabled),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes applied to the row trigger button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Label and optional [`Indicator`] or icon.
    pub children: Element,
}

/// Interactive row button that selects a node and toggles expansion when it has children.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut tree: TreeContext = use_context();
    let item: TreeItemContext = use_context();
    let val = (item.value)();
    let is_disabled = (item.disabled)();
    let is_expanded = (tree.expanded)().iter().any(|v| v == &val);
    let is_selected = (tree.selected)().iter().any(|v| v == &val);

    let mut item_refs_drop = tree.item_refs;
    use_drop(move || {
        let drop_val = (item.value)();
        item_refs_drop.write().retain(|(id, _)| id != &drop_val);
    });

    let toggle_expand = move |value: &str, force: Option<bool>| {
        let mut next = (tree.expanded)();
        let currently = next.iter().any(|v| v == value);
        let target = force.unwrap_or(!currently);
        if target && !currently {
            next.push(value.to_string());
        } else if !target && currently {
            next.retain(|v| v != value);
        }
        tree.set_expanded.call(next);
    };

    let select_item = move |value: &str| {
        if (tree.multi_select)() {
            let mut next = (tree.selected)();
            if next.iter().any(|v| v == value) {
                next.retain(|v| v != value);
            } else {
                next.push(value.to_string());
            }
            tree.set_selected.call(next);
        } else {
            tree.set_selected.call(vec![value.to_string()]);
        }
    };

    let focus_item_at = move |target: Option<usize>| {
        let Some(idx) = target else { return };
        let md = tree.item_refs.read().get(idx).map(|(_, d)| d.clone());
        if let Some(data) = md {
            spawn(async move {
                let _ = data.set_focus(true).await;
            });
        }
    };

    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            "data-tree-trigger": "",
            "data-expanded": data_flag(is_expanded),
            "data-selected": data_flag(is_selected),
            "data-disabled": data_flag(is_disabled),
            onmounted: move |evt| {
                let mount_val = (item.value)();
                let mut refs = tree.item_refs.write();
                if let Some(entry) = refs.iter_mut().find(|(id, _)| id == &mount_val) {
                    entry.1 = evt.data();
                } else {
                    refs.push((mount_val, evt.data()));
                }
            },
            onclick: move |_| {
                if (item.disabled)() {
                    return;
                }
                let click_val = (item.value)();
                select_item(&click_val);
                if (item.has_children)() {
                    toggle_expand(&click_val, None);
                }
            },
            onkeydown: move |evt| {
                if (item.disabled)() {
                    return;
                }
                let key_val = (item.value)();
                match evt.key() {
                    Key::Named(NamedKey::ArrowDown) => {
                        let refs = tree.item_refs.read();
                        let len = refs.len();
                        let pos = refs.iter().position(|(id, _)| id == &key_val);
                        drop(refs);
                        if let Some(i) = pos {
                            if i + 1 < len {
                                evt.prevent_default();
                                focus_item_at(Some(i + 1));
                            }
                        }
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        let refs = tree.item_refs.read();
                        let pos = refs.iter().position(|(id, _)| id == &key_val);
                        drop(refs);
                        if let Some(i) = pos {
                            if i > 0 {
                                evt.prevent_default();
                                focus_item_at(Some(i - 1));
                            }
                        }
                    }
                    Key::Named(NamedKey::Home) => {
                        let has_items = !tree.item_refs.read().is_empty();
                        if has_items {
                            evt.prevent_default();
                            focus_item_at(Some(0));
                        }
                    }
                    Key::Named(NamedKey::End) => {
                        let len = tree.item_refs.read().len();
                        if len > 0 {
                            evt.prevent_default();
                            focus_item_at(Some(len - 1));
                        }
                    }
                    Key::Named(NamedKey::ArrowRight) => {
                        if (item.has_children)() {
                            evt.prevent_default();
                            toggle_expand(&key_val, Some(true));
                        }
                    }
                    Key::Named(NamedKey::ArrowLeft) => {
                        let currently_expanded = (tree.expanded)().iter().any(|v| v == &key_val);
                        if (item.has_children)() && currently_expanded {
                            evt.prevent_default();
                            toggle_expand(&key_val, Some(false));
                        }
                    }
                    Key::Named(NamedKey::Enter) => {
                        evt.prevent_default();
                        select_item(&key_val);
                        if (item.has_children)() {
                            toggle_expand(&key_val, None);
                        }
                    }
                    Key::Character(ref s) if s == " " => {
                        evt.prevent_default();
                        select_item(&key_val);
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Additional HTML attributes applied to the nested `role="group"` container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Nested child [`Item`] elements.
    pub children: Element,
}

/// Collapsible child group (`role="group"`) rendered when its parent [`Item`] is expanded.
#[component]
pub fn Content(props: ContentProps) -> Element {
    let tree: TreeContext = use_context();
    let mut item: TreeItemContext = use_context();

    use_effect(move || {
        item.has_children.set(true);
    });

    let val = (item.value)();
    let is_expanded = (tree.expanded)().iter().any(|v| v == &val);
    if !is_expanded {
        return rsx! {};
    }

    rsx! {
        div {
            role: "group",
            "data-tree-content": "",
            "data-state": "open",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Additional HTML attributes applied to the expand/collapse indicator span.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom icon; defaults to a chevron glyph (`"▸"` / `"▾"`).
    #[props(default)]
    pub children: Element,
}

/// Expand/collapse chevron indicator bound to the parent [`Item`] state.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let tree: TreeContext = use_context();
    let item: TreeItemContext = use_context();
    let val = (item.value)();
    let is_expanded = (tree.expanded)().iter().any(|v| v == &val);
    let has_children = props.children != VNode::empty();

    rsx! {
        span {
            aria_hidden: "true",
            "data-tree-indicator": "",
            "data-expanded": data_flag(is_expanded),
            ..props.attributes,
            if has_children {
                {props.children}
            } else if is_expanded {
                "▾"
            } else {
                "▸"
            }
        }
    }
}
