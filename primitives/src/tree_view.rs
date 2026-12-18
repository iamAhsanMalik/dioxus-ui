//! Headless hierarchical tree view primitive (`TreeView::Root`, `Item`, `Trigger`, `Content`,
//! `Indicator`) with WAI-ARIA `role="tree"` / `role="treeitem"` / `role="group"` semantics and
//! zero `document::eval`.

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
}

#[derive(Clone)]
struct TreeItemContext {
    value: String,
    level: usize,
    disabled: bool,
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

    use_context_provider(|| TreeContext {
        expanded,
        set_expanded,
        selected,
        set_selected,
        multi_select: props.multi_select,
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

    use_context_provider(|| TreeItemContext {
        value: props.value.clone(),
        level,
        disabled: props.disabled,
        has_children,
    });

    let is_expanded = (tree.expanded)().iter().any(|v| v == &props.value);
    let is_selected = (tree.selected)().iter().any(|v| v == &props.value);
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
            "data-value": "{props.value}",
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
    let tree: TreeContext = use_context();
    let item: TreeItemContext = use_context();
    let val_click = item.value.clone();
    let val_key = item.value.clone();
    let is_expanded = (tree.expanded)().iter().any(|v| v == &item.value);
    let is_selected = (tree.selected)().iter().any(|v| v == &item.value);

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

    rsx! {
        button {
            r#type: "button",
            disabled: item.disabled,
            "data-tree-trigger": "",
            "data-expanded": data_flag(is_expanded),
            "data-selected": data_flag(is_selected),
            "data-disabled": data_flag(item.disabled),
            onclick: move |_| {
                if item.disabled {
                    return;
                }
                select_item(&val_click);
                if (item.has_children)() {
                    toggle_expand(&val_click, None);
                }
            },
            onkeydown: move |evt| {
                if item.disabled {
                    return;
                }
                match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => {
                        if (item.has_children)() {
                            evt.prevent_default();
                            toggle_expand(&val_key, Some(true));
                        }
                    }
                    Key::Named(NamedKey::ArrowLeft) => {
                        if (item.has_children)() && is_expanded {
                            evt.prevent_default();
                            toggle_expand(&val_key, Some(false));
                        }
                    }
                    Key::Named(NamedKey::Enter) => {
                        evt.prevent_default();
                        select_item(&val_key);
                        if (item.has_children)() {
                            toggle_expand(&val_key, None);
                        }
                    }
                    Key::Character(ref s) if s == " " => {
                        evt.prevent_default();
                        select_item(&val_key);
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

    let is_expanded = (tree.expanded)().iter().any(|v| v == &item.value);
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
    let is_expanded = (tree.expanded)().iter().any(|v| v == &item.value);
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
