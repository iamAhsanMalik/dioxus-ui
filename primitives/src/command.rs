//! Accessible, searchable command palette primitive (Cmd+K style) with keyboard navigation.

use crate::{data_flag, use_id_or, use_unique_id};
use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

#[derive(Clone, PartialEq)]
struct CommandItemEntry {
    value: String,
    search_text: String,
    disabled: bool,
    dom_id: String,
    on_select: Callback<String>,
}

#[derive(Clone, Copy)]
struct CommandCtx {
    list_id: Memo<String>,
    query: Signal<String>,
    active_value: Signal<Option<String>>,
    items: Signal<Vec<CommandItemEntry>>,
    on_select: Callback<String>,
    on_query_change: Callback<String>,
    loop_navigation: ReadSignal<bool>,
}

impl CommandCtx {
    fn set_query(&mut self, next: String) {
        self.query.set(next.clone());
        self.on_query_change.call(next);
    }

    fn matches(&self, search_text: &str) -> bool {
        let q = (self.query)();
        let q = q.trim();
        if q.is_empty() {
            return true;
        }
        search_text.to_lowercase().contains(&q.to_lowercase())
    }

    fn visible_enabled_values(&self) -> Vec<String> {
        self.items
            .read()
            .iter()
            .filter(|item| !item.disabled && self.matches(&item.search_text))
            .map(|item| item.value.clone())
            .collect()
    }

    fn visible_count(&self) -> usize {
        self.items
            .read()
            .iter()
            .filter(|item| self.matches(&item.search_text))
            .count()
    }

    fn active_dom_id(&self) -> Option<String> {
        let active = (self.active_value)()?;
        self.items
            .read()
            .iter()
            .find(|item| item.value == active && self.matches(&item.search_text))
            .map(|item| item.dom_id.clone())
    }

    fn move_active(&mut self, delta: isize) {
        let visible = self.visible_enabled_values();
        if visible.is_empty() {
            self.active_value.set(None);
            return;
        }
        let current_idx = (self.active_value)().and_then(|v| visible.iter().position(|x| x == &v));
        let len = visible.len() as isize;
        let next_idx = match current_idx {
            Some(idx) => {
                let raw = idx as isize + delta;
                if (self.loop_navigation)() {
                    raw.rem_euclid(len) as usize
                } else {
                    raw.clamp(0, len - 1) as usize
                }
            }
            None => {
                if delta >= 0 {
                    0
                } else {
                    visible.len() - 1
                }
            }
        };
        self.active_value.set(visible.get(next_idx).cloned());
    }

    fn select_active(&self) {
        if let Some(active) = (self.active_value)() {
            let item_on_select = self
                .items
                .read()
                .iter()
                .find(|it| it.value == active && !it.disabled && self.matches(&it.search_text))
                .map(|it| it.on_select);
            if let Some(cb) = item_on_select {
                cb.call(active.clone());
                self.on_select.call(active);
            }
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Optional ID for the command listbox.
    #[props(default)]
    pub list_id: ReadSignal<Option<String>>,

    /// Initial search query.
    #[props(default)]
    pub default_query: String,

    /// Whether arrow navigation wraps from end to start (defaults to `true`).
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub loop_navigation: ReadSignal<bool>,

    /// Called when an item is selected via click or Enter.
    #[props(default)]
    pub on_select: Callback<String>,

    /// Called when the search query changes.
    #[props(default)]
    pub on_query_change: Callback<String>,

    /// Additional attributes applied to the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Command parts (`Input`, `List`, `Empty`, `Group`, `Item`, `Separator`).
    pub children: Element,
}

/// Searchable command menu root with built-in filtering and keyboard navigation.
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Command;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Command::Root {
///             Command::Input { placeholder: "Type a command..." }
///             Command::List {
///                 Command::Empty { "No commands found." }
///                 Command::Group {
///                     Command::GroupLabel { "Actions" }
///                     Command::Item { value: "new-file", "New File" }
///                     Command::Item { value: "settings", "Open Settings" }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let gen_id = use_unique_id();
    let list_id = use_id_or(gen_id, props.list_id);
    let query = use_signal(|| props.default_query.clone());
    let active_value = use_signal(|| None::<String>);
    let items = use_signal(Vec::<CommandItemEntry>::new);

    let mut ctx = use_context_provider(|| CommandCtx {
        list_id,
        query,
        active_value,
        items,
        on_select: props.on_select,
        on_query_change: props.on_query_change,
        loop_navigation: props.loop_navigation,
    });

    // keep active selection aligned with current visible items
    use_effect(move || {
        let visible = ctx.visible_enabled_values();
        let current = ctx.active_value.peek().clone();
        let still_visible = current.as_ref().is_some_and(|v| visible.contains(v));
        if !still_visible {
            let next = visible.first().cloned();
            if current != next {
                ctx.active_value.set(next);
            }
        }
    });

    rsx! {
        div {
            "data-command": "true",
            onkeydown: move |evt: KeyboardEvent| {
                match evt.key() {
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        ctx.move_active(1);
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        ctx.move_active(-1);
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        let visible = ctx.visible_enabled_values();
                        ctx.active_value.set(visible.first().cloned());
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        let visible = ctx.visible_enabled_values();
                        ctx.active_value.set(visible.last().cloned());
                    }
                    Key::Named(NamedKey::Enter) => {
                        evt.prevent_default();
                        ctx.select_active();
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Optional placeholder text.
    #[props(default)]
    pub placeholder: Option<String>,

    /// Called when the search input value changes.
    #[props(default)]
    pub on_value_change: Callback<String>,

    /// Additional attributes applied to the `<input>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Search input that filters [`Item`]s in real time.
#[component]
pub fn Input(props: InputProps) -> Element {
    let mut ctx: CommandCtx = use_context();

    rsx! {
        input {
            r#type: "text",
            role: "combobox",
            autocomplete: "off",
            aria_autocomplete: "list",
            aria_expanded: "true",
            aria_controls: (ctx.list_id)(),
            aria_activedescendant: ctx.active_dom_id(),
            value: (ctx.query)(),
            placeholder: props.placeholder,
            "data-command-input": "true",
            oninput: move |evt| {
                let next = evt.value();
                ctx.set_query(next.clone());
                props.on_value_change.call(next);
            },
            ..props.attributes,
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Accessible label for the command listbox.
    #[props(default = "Suggestions".to_string())]
    pub aria_label: String,

    /// Additional attributes applied to the listbox element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Command list contents (`Empty`, `Group`, `Item`, `Separator`).
    pub children: Element,
}

/// Listbox container for command groups and items (`role="listbox"`).
#[component]
pub fn List(props: ListProps) -> Element {
    let ctx: CommandCtx = use_context();

    rsx! {
        div {
            id: (ctx.list_id)(),
            role: "listbox",
            aria_label: props.aria_label,
            "data-command-list": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Empty`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyProps {
    /// Additional attributes applied to the empty state element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Empty-state message.
    pub children: Element,
}

/// Rendered only when no command items match the current search query.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    let ctx: CommandCtx = use_context();
    let is_empty = ctx.visible_count() == 0;

    rsx! {
        if is_empty {
            div {
                role: "presentation",
                "data-command-empty": "true",
                ..props.attributes,
                {props.children}
            }
        }
    }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional attributes applied to the group element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Group contents (`GroupLabel` and `Item`s).
    pub children: Element,
}

/// Semantic grouping of related command items (`role="group"`).
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! {
        div {
            role: "group",
            "data-command-group": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`GroupLabel`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupLabelProps {
    /// Additional attributes applied to the label element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Group heading content.
    pub children: Element,
}

/// Heading label for a [`Group`].
#[component]
pub fn GroupLabel(props: GroupLabelProps) -> Element {
    rsx! {
        div {
            "data-command-group-label": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Unique value identifying this command item.
    pub value: String,

    /// Optional extra keywords used for filtering alongside `value`.
    #[props(default)]
    pub keywords: Option<String>,

    /// Whether this item is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Optional per-item selection callback.
    #[props(default)]
    pub on_select: Callback<String>,

    /// Additional attributes applied to the item element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Item content.
    pub children: Element,
}

/// Selectable command option (`role="option"`). Hidden automatically when filtered out.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx: CommandCtx = use_context();
    let dom_id = use_unique_id();
    let value_for_reg = props.value.clone();
    let search_text = match &props.keywords {
        Some(kw) if !kw.is_empty() => format!("{} {}", props.value, kw),
        _ => props.value.clone(),
    };

    let disabled = (props.disabled)();
    let entry = CommandItemEntry {
        value: value_for_reg.clone(),
        search_text: search_text.clone(),
        disabled,
        dom_id: dom_id(),
        on_select: props.on_select,
    };

    // register synchronously on first render so SSR & Empty state see items immediately
    use_hook(|| {
        let mut list = ctx.items.write();
        if !list.iter().any(|x| x.value == entry.value) {
            list.push(entry.clone());
        }
    });

    let drop_val = props.value.clone();
    use_drop(move || {
        ctx.items.write().retain(|x| x.value != drop_val);
    });

    let visible = ctx.matches(&search_text);
    let is_active = (ctx.active_value)().as_deref() == Some(props.value.as_str());
    let click_value = props.value.clone();
    let hover_value = props.value.clone();

    rsx! {
        if visible {
            div {
                id: dom_id(),
                role: "option",
                aria_selected: if is_active { "true" } else { "false" },
                aria_disabled: disabled.then_some("true"),
                "data-command-item": "true",
                "data-value": props.value.clone(),
                "data-selected": data_flag(is_active),
                "data-disabled": data_flag(disabled),
                onmouseenter: move |_| {
                    if !disabled {
                        ctx.active_value.set(Some(hover_value.clone()));
                    }
                },
                onclick: move |_| {
                    if !disabled {
                        ctx.active_value.set(Some(click_value.clone()));
                        props.on_select.call(click_value.clone());
                        ctx.on_select.call(click_value.clone());
                    }
                },
                ..props.attributes,
                {props.children}
            }
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional attributes applied to the separator element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual separator between command groups or items.
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    rsx! {
        div {
            role: "presentation",
            aria_hidden: "true",
            "data-command-separator": "true",
            ..props.attributes,
        }
    }
}
