//! Defines the [`Root`] component and its sub-components.

use std::collections::HashMap;

use crate::{
    collection::{collection_item, use_collection_provider, use_item, CollectionState},
    use_controlled, use_id_or, use_unique_id,
};
use dioxus_core::prelude::*;

#[derive(Clone, Copy)]
struct TabsContext {
    // State
    value: ReadSignal<String>,
    set_value: Callback<String>,
    disabled: ReadSignal<bool>,

    // Focus state
    focus: CollectionState,

    // Orientation
    horizontal: ReadSignal<bool>,

    // ARIA attributes keyed by tab value
    tab_content_ids: Signal<HashMap<String, String>>,
    tab_trigger_ids: Signal<HashMap<String, String>>,
}

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// The controlled value of the active tab.
    pub value: ReadSignal<Option<String>>,

    /// The default active tab value when uncontrolled.
    #[props(default)]
    pub default_value: String,

    /// Callback fired when the active tab changes.
    #[props(default)]
    pub on_value_change: Callback<String>,

    /// Whether the tabs are disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Whether the tabs are horizontal.
    #[props(default)]
    pub horizontal: ReadSignal<bool>,

    /// Whether focus should loop around when reaching the end.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,

    /// Additional attributes to apply to the tabs element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the tabs component.
    pub children: Element,
}

/// # Root
///
/// The `Root` component creates a tabbed interface that allows users to switch between different panels
/// of content. The [`Tab`] component is used to switch between the different [`Panel`]s.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Tabs;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Tabs::Root {
///             default_value: "tab1".to_string(),
///             horizontal: true,
///             Tabs::List {
///                 Tabs::Tab {
///                     value: "tab1".to_string(),
///                     index: 0usize,
///                     "Tab 1"
///                 }
///                 Tabs::Tab {
///                     value: "tab2".to_string(),
///                     index: 1usize,
///                     "Tab 2"
///                 }
///             }
///             Tabs::Panel {
///                 index: 0usize,
///                 value: "tab1".to_string(),
///                 "Tab 1 Content"
///             }
///             Tabs::Panel {
///                 index: 1usize,
///                 value: "tab2".to_string(),
///                 "Tab 2 Content"
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Root`] component defines the following data attributes you can use to control styling:
/// - `data-orientation`: Indicates the orientation of the tabs. Values are `horizontal` or `vertical`.
/// - `data-disabled`: Indicates if the tabs are disabled. Values are `true` or `false`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (value, set_value) =
        use_controlled(props.value, props.default_value, props.on_value_change);

    let focus = use_collection_provider(props.roving_loop);
    let mut ctx = use_context_provider(|| TabsContext {
        value: value.into(),
        set_value,
        disabled: props.disabled,

        focus,

        horizontal: props.horizontal,
        tab_content_ids: Signal::new(HashMap::new()),
        tab_trigger_ids: Signal::new(HashMap::new()),
    });

    rsx! {
        div {
            "data-orientation": if (props.horizontal)() { "horizontal" } else { "vertical" },
            "data-disabled": (props.disabled)(),

            onfocusout: move |_| ctx.focus.clear_focus(),
            ..props.attributes,

            {props.children}
        }
    }
}

/// The props for the [`List`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Additional attributes to apply to the tab list element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the tab list component.
    pub children: Element,
}

/// # List
///
/// The `List` component contains a list of [`Tab`] components that allow users to switch between different tabs.
///
/// This must be used inside a [`Root`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Tabs;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Tabs::Root {
///             default_value: "tab1".to_string(),
///             horizontal: true,
///             Tabs::List {
///                 Tabs::Tab {
///                     value: "tab1".to_string(),
///                     index: 0usize,
///                     "Tab 1"
///                 }
///                 Tabs::Tab {
///                     value: "tab2".to_string(),
///                     index: 1usize,
///                     "Tab 2"
///                 }
///             }
///             Tabs::Panel {
///                 index: 0usize,
///                 value: "tab1".to_string(),
///                 "Tab 1 Content"
///             }
///             Tabs::Panel {
///                 index: 1usize,
///                 value: "tab2".to_string(),
///                 "Tab 2 Content"
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn List(props: ListProps) -> Element {
    let ctx: TabsContext = use_context();
    rsx! {
        div {
            role: "tablist",
            aria_orientation: if (ctx.horizontal)() { "horizontal" } else { "vertical" },
            ..props.attributes,

            {props.children}
        }
    }
}

/// The props for the [`Tab`] component
#[derive(Props, Clone, PartialEq)]
pub struct TabProps {
    /// The value of the tab trigger, which is used to identify the corresponding tab content. This
    /// must match the `value` prop of the corresponding [`Panel`].
    pub value: String,
    /// The index of the tab trigger. This is used to define the focus order for keyboard navigation.
    pub index: ReadSignal<usize>,

    /// Whether the tab trigger is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Whether the tab trigger supports closing (e.g. via Delete key or close button).
    #[props(default)]
    pub closable: bool,

    /// Optional callback fired with the tab `value` when a closable tab is closed.
    #[props(default)]
    pub on_close: Option<Callback<String>>,

    /// The ID of the tab trigger element.
    pub id: Option<String>,
    /// The class of the tab trigger element.
    pub class: Option<String>,

    /// Additional attributes to apply to the tab trigger element.
    #[props(extends = GlobalAttributes)]
    #[props(extends = button)]
    pub attributes: Vec<Attribute>,

    /// The children of the tab trigger component.
    pub children: Element,
}

/// # Tab
///
/// The `Tab` component is a button that switches to the [`Panel`] with the same `value` when clicked.
///
/// This must be used inside a [`List`] component.
///
/// ## Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Tabs;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Tabs::Root {
///             default_value: "tab1".to_string(),
///             horizontal: true,
///             Tabs::List {
///                 Tabs::Tab {
///                     value: "tab1".to_string(),
///                     index: 0usize,
///                     "Tab 1"
///                 }
///                 Tabs::Tab {
///                     value: "tab2".to_string(),
///                     index: 1usize,
///                     "Tab 2"
///                 }
///             }
///             Tabs::Panel {
///                 index: 0usize,
///                 value: "tab1".to_string(),
///                 "Tab 1 Content"
///             }
///             Tabs::Panel {
///                 index: 1usize,
///                 value: "tab2".to_string(),
///                 "Tab 2 Content"
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Tab`] component defines the following data attributes you can use to control styling:
/// - `data-state`: Indicates the state of the tab trigger. Values are `active` or `inactive`.
/// - `data-disabled`: Indicates if the tab trigger is disabled. Values are `true` or `false`.
#[component]
pub fn Tab(props: TabProps) -> Element {
    let mut ctx: TabsContext = use_context();

    let value = props.value.clone();
    let close_value = props.value.clone();
    let selected = use_memo(move || (ctx.value)() == value);

    let disabled = move || (ctx.disabled)() || (props.disabled)();
    let item = use_item(
        collection_item(ctx.focus, props.index)
            .disabled(disabled)
            .selected(move || selected.cloned()),
    );
    let onmounted = item.onmounted();
    let tab_index = item.tabindex;
    let uuid = use_unique_id();
    let tab_id = props.id.clone().unwrap_or_else(|| uuid.cloned());
    let tab_id_for_effect = tab_id.clone();
    let value_for_effect = props.value.clone();
    let value_for_drop = props.value.clone();
    let value_for_controls = props.value.clone();

    use_effect(move || {
        let needs_update = ctx
            .tab_trigger_ids
            .peek()
            .get(&value_for_effect)
            .map(|existing| existing != &tab_id_for_effect)
            .unwrap_or(true);
        if needs_update {
            ctx.tab_trigger_ids
                .write()
                .insert(value_for_effect.clone(), tab_id_for_effect.clone());
        }
    });

    use_drop(move || {
        ctx.tab_trigger_ids.write().remove(&value_for_drop);
    });

    rsx! {
        button {
            role: "tab",
            id: tab_id,
            class: props.class,
            tabindex: tab_index,
            type: "button",

            aria_selected: selected,
            aria_controls: (ctx.tab_content_ids)().get(&value_for_controls).cloned(),
            "data-state": if selected() { "active" } else { "inactive" },
            "data-disabled": disabled(),
            "data-closable": if props.closable { "true" } else { "false" },
            disabled: disabled(),

            onmounted,
            onclick: move |_| {
                let value = props.value.clone();
                if !selected() {
                    ctx.set_value.call(value);
                }
            },

            onfocus: move |_| ctx.focus.set_focus(Some((props.index)())),

            onkeydown: move |event: Event<KeyboardData>| {
                let key = event.key();
                let horizontal = (ctx.horizontal)();
                let mut prevent_default = true;
                match key {
                    Key::Named(NamedKey::ArrowUp) if !horizontal => ctx.focus.focus_prev(),
                    Key::Named(NamedKey::ArrowDown) if !horizontal => ctx.focus.focus_next(),
                    Key::Named(NamedKey::ArrowLeft) if horizontal => ctx.focus.focus_prev(),
                    Key::Named(NamedKey::ArrowRight) if horizontal => ctx.focus.focus_next(),
                    Key::Named(NamedKey::Home) => ctx.focus.focus_first(),
                    Key::Named(NamedKey::End) => ctx.focus.focus_last(),
                    Key::Named(NamedKey::Delete) if props.closable => {
                        if let Some(on_close) = &props.on_close {
                            on_close.call(close_value.clone());
                        }
                    }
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

/// The props for the [`Panel`] component
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// The value of the tab content, which must match the `value` prop of the corresponding [`Tab`].
    pub value: String,

    /// The ID of the tab content element.
    pub id: ReadSignal<Option<String>>,
    /// The class of the tab content element.
    pub class: Option<String>,

    /// The index of the tab content. This is used to define the focus order for keyboard navigation.
    pub index: ReadSignal<usize>,

    /// When `true`, keeps the panel's children mounted in the DOM (hidden) while inactive to preserve internal state.
    #[props(default)]
    pub keep_mounted: bool,

    /// Additional attributes to apply to the tab content element.
    #[props(extends = GlobalAttributes)]
    #[props(extends = div)]
    pub attributes: Vec<Attribute>,

    /// The children of the tab content element.
    pub children: Element,
}

/// # Panel
///
/// The content of a tab panel. This component will only be rendered when its corresponding [`Tab`] is active.
///
/// This should be used inside a [`Root`] component.
///
/// ## Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Tabs;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Tabs::Root {
///             default_value: "tab1".to_string(),
///             horizontal: true,
///             Tabs::List {
///                 Tabs::Tab {
///                     value: "tab1".to_string(),
///                     index: 0usize,
///                     "Tab 1"
///                 }
///                 Tabs::Tab {
///                     value: "tab2".to_string(),
///                     index: 1usize,
///                     "Tab 2"
///                 }
///             }
///             Tabs::Panel {
///                 index: 0usize,
///                 value: "tab1".to_string(),
///                 "Tab 1 Content"
///             }
///             Tabs::Panel {
///                 index: 1usize,
///                 value: "tab2".to_string(),
///                 "Tab 2 Content"
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Tab`] component defines the following data attributes you can use to control styling:
/// - `data-state`: Indicates the state of the tab trigger. Values are `active` or `inactive`.
#[component]
pub fn Panel(props: PanelProps) -> Element {
    let mut ctx: TabsContext = use_context();
    let value_for_memo = props.value.clone();
    let selected = use_memo(move || (ctx.value)() == value_for_memo);
    let uuid = use_unique_id();
    let id = use_id_or(uuid, props.id);

    let value_for_effect = props.value.clone();
    let value_for_drop = props.value.clone();
    let value_for_label = props.value.clone();

    use_effect(move || {
        ctx.tab_content_ids
            .write()
            .insert(value_for_effect.clone(), id());
    });

    use_drop(move || {
        ctx.tab_content_ids.write().remove(&value_for_drop);
    });

    let labelledby = (ctx.tab_trigger_ids)()
        .get(&value_for_label)
        .filter(|s| !s.is_empty())
        .cloned();

    rsx! {
        div {
            role: "tabpanel",
            id,
            aria_labelledby: labelledby,
            class: props.class,

            tabindex: "0",
            "data-state": if selected() { "active" } else { "inactive" },
            hidden: !selected(),
            ..props.attributes,

            if selected() || props.keep_mounted {
                {props.children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_keep_mounted_and_closable_render_via_ssr() {
        #[component]
        fn Demo() -> Element {
            rsx! {
                Root {
                    default_value: "a".to_string(),
                    horizontal: true,
                    List {
                        Tab { value: "a".to_string(), index: 0usize, closable: true, "Tab A" }
                        Tab { value: "b".to_string(), index: 1usize, "Tab B" }
                    }
                    Panel { value: "a".to_string(), index: 0usize, "Panel A" }
                    Panel { value: "b".to_string(), index: 1usize, keep_mounted: true, "Preserved B" }
                }
            }
        }

        let mut dom = VirtualDom::new(Demo);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-closable="true""#));
        assert!(html.contains("Panel A"));
        assert!(html.contains("Preserved B"));
    }
}
