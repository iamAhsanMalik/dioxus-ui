//! Defines the [`Root`] component and its sub-components for a headless search field
//! with built-in dropdown/combobox suggestions, optional scope filtering, loading state,
//! clear button, and full keyboard navigation.

use crate::{
    data_flag, use_controlled, use_global_escape_listener, use_global_shortcut, use_id_or,
    use_outside_dismiss, use_unique_id,
};
use dioxus_core::prelude::keyboard_types::{Key, NamedKey};
use dioxus_core::prelude::*;

#[derive(Clone, Copy)]
struct SearchFieldCtx {
    root_id: Memo<String>,
    listbox_id: Memo<String>,
    value: Memo<String>,
    set_value: Callback<String>,
    open: Memo<bool>,
    set_open: Callback<bool>,
    scope: Memo<Option<String>>,
    set_scope: Callback<Option<String>>,
    loading: ReadSignal<bool>,
    disabled: ReadSignal<bool>,
    open_on_focus: bool,
    auto_filter: bool,
    active_index: Signal<Option<usize>>,
    registered_values: Signal<Vec<String>>,
    on_submit: Callback<String>,
    on_select: Callback<String>,
    on_clear: Callback<()>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Optional custom DOM id for the root container.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,
    /// Controlled search query value.
    #[props(default)]
    pub value: ReadSignal<Option<String>>,
    /// Initial uncontrolled search query value.
    #[props(default)]
    pub default_value: String,
    /// Called whenever the search query changes.
    #[props(default)]
    pub on_value_change: Callback<String>,
    /// Controlled dropdown open state.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,
    /// Initial uncontrolled dropdown open state.
    #[props(default = false)]
    pub default_open: bool,
    /// Called whenever the dropdown open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Controlled active search scope (e.g. `"All"`, `"Movies"`, `"SKUs"`).
    #[props(default)]
    pub scope: ReadSignal<Option<Option<String>>>,
    /// Initial uncontrolled search scope.
    #[props(default)]
    pub default_scope: Option<String>,
    /// Called whenever the search scope changes.
    #[props(default)]
    pub on_scope_change: Callback<Option<String>>,
    /// Whether an async search request is currently in flight.
    #[props(default)]
    pub loading: ReadSignal<bool>,
    /// Whether the search field is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Whether focusing the input automatically opens the dropdown. Defaults to `true`.
    #[props(default = true)]
    pub open_on_focus: bool,
    /// Whether [`Option()`] items automatically filter against the current query. Defaults to `true`.
    #[props(default = true)]
    pub auto_filter: bool,
    /// Optional Ctrl/Cmd shortcut key (e.g. `Some("k")`) that opens the search dropdown.
    #[props(default)]
    pub shortcut_key: Option<&'static str>,
    /// Called when the user presses Enter with no active option highlighted.
    #[props(default)]
    pub on_submit: Callback<String>,
    /// Called when the user selects a dropdown suggestion.
    #[props(default)]
    pub on_select: Callback<String>,
    /// Called when the user clicks the clear button.
    #[props(default)]
    pub on_clear: Callback<()>,
    /// Additional attributes on the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Children of the search field.
    pub children: Element,
}

/// Root container and state provider for a searchable input + dropdown combobox.
#[component]
pub fn Root(props: RootProps) -> Element {
    let gen_id = use_unique_id();
    let root_id = use_id_or(gen_id, props.id);
    let listbox_id = use_memo(move || format!("{}-listbox", root_id()));

    let (value, set_value) = use_controlled(
        props.value,
        props.default_value.clone(),
        props.on_value_change,
    );
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let (scope, set_scope) = use_controlled(
        props.scope,
        props.default_scope.clone(),
        props.on_scope_change,
    );

    let active_index = use_signal(|| None::<usize>);
    let registered_values = use_signal(Vec::<String>::new);

    use_outside_dismiss(root_id, move || {
        if open() {
            set_open.call(false);
        }
    });

    use_global_escape_listener(move || {
        if open() {
            set_open.call(false);
        }
    });

    let shortcut_key = props.shortcut_key.unwrap_or("");
    let has_shortcut = props.shortcut_key.is_some();
    use_global_shortcut(shortcut_key, true, move || {
        if has_shortcut && !(props.disabled)() {
            set_open.call(true);
        }
    });

    use_context_provider(|| SearchFieldCtx {
        root_id,
        listbox_id,
        value,
        set_value,
        open,
        set_open,
        scope,
        set_scope,
        loading: props.loading,
        disabled: props.disabled,
        open_on_focus: props.open_on_focus,
        auto_filter: props.auto_filter,
        active_index,
        registered_values,
        on_submit: props.on_submit,
        on_select: props.on_select,
        on_clear: props.on_clear,
    });

    let is_open = open();
    let is_loading = (props.loading)();
    let is_disabled = (props.disabled)();
    let has_value = !value().is_empty();

    rsx! {
        div {
            id: root_id,
            role: "search",
            "data-state": if is_open { "open" } else { "closed" },
            "data-loading": data_flag(is_loading),
            "data-disabled": data_flag(is_disabled),
            "data-empty": data_flag(!has_value),
            aria_busy: is_loading.then_some("true"),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Control`].
#[derive(Props, Clone, PartialEq)]
pub struct ControlProps {
    /// Additional attributes on the control wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Children inside the input bar (icon, scope, input, spinner, clear, shortcut).
    pub children: Element,
}

/// Visual input bar wrapper grouping leading icon, scope selector, input, clear button, and shortcut badge.
#[component]
pub fn Control(props: ControlProps) -> Element {
    rsx! {
        div {
            "data-search-control": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Scope`].
#[derive(Props, Clone, PartialEq)]
pub struct ScopeProps {
    /// List of available search scopes (e.g. `["All", "Tracks", "Playlists"]`).
    pub scopes: Vec<String>,
    /// Accessible label for the scope selector.
    #[props(default = "Search scope".to_string())]
    pub aria_label: String,
    /// Additional attributes on the `<select>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Optional inline scope selector inside the search control bar.
#[component]
pub fn Scope(props: ScopeProps) -> Element {
    let ctx = use_context::<SearchFieldCtx>();
    let current =
        (ctx.scope)().unwrap_or_else(|| props.scopes.first().cloned().unwrap_or_default());
    let disabled = (ctx.disabled)();

    rsx! {
        select {
            aria_label: "{props.aria_label}",
            disabled,
            value: "{current}",
            onchange: move |e: FormEvent| {
                let next = e.value();
                ctx.set_scope.call(if next.is_empty() { None } else { Some(next) });
            },
            ..props.attributes,
            for s in props.scopes {
                option {
                    key: "scope-{s}",
                    value: "{s}",
                    selected: s == current,
                    "{s}"
                }
            }
        }
    }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Placeholder text shown when query is empty.
    #[props(default = "Search...".to_string())]
    pub placeholder: String,
    /// Additional attributes on the `<input>` element.
    #[props(extends = GlobalAttributes)]
    #[props(extends = input)]
    pub attributes: Vec<Attribute>,
}

/// Accessible combobox search `<input>` with keyboard navigation (`ArrowDown`, `ArrowUp`, `Enter`, `Escape`).
#[component]
pub fn Input(props: InputProps) -> Element {
    let mut ctx = use_context::<SearchFieldCtx>();
    let current_val = (ctx.value)();
    let is_open = (ctx.open)();
    let disabled = (ctx.disabled)();
    let listbox_id = (ctx.listbox_id)();
    let active_descendant = (ctx.active_index)().map(|i| format!("{}-opt-{i}", (ctx.root_id)()));

    rsx! {
        input {
            r#type: "search",
            role: "combobox",
            autocomplete: "off",
            aria_autocomplete: "list",
            aria_expanded: if is_open { "true" } else { "false" },
            aria_controls: "{listbox_id}",
            aria_activedescendant: active_descendant,
            placeholder: "{props.placeholder}",
            value: "{current_val}",
            disabled,
            onfocus: move |_| {
                if ctx.open_on_focus && !disabled {
                    ctx.set_open.call(true);
                }
            },
            oninput: move |e: FormEvent| {
                let next = e.value();
                ctx.set_value.call(next);
                ctx.active_index.set(None);
                ctx.set_open.call(true);
            },
            onkeydown: move |e: KeyboardEvent| {
                match e.key() {
                    Key::Named(NamedKey::ArrowDown) => {
                        e.prevent_default();
                        ctx.set_open.call(true);
                        let len = ctx.registered_values.read().len();
                        if len > 0 {
                            let next = match (ctx.active_index)() {
                                Some(i) => (i + 1) % len,
                                None => 0,
                            };
                            ctx.active_index.set(Some(next));
                        }
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        e.prevent_default();
                        let len = ctx.registered_values.read().len();
                        if len > 0 {
                            let next = match (ctx.active_index)() {
                                Some(0) | None => len - 1,
                                Some(i) => i - 1,
                            };
                            ctx.active_index.set(Some(next));
                        }
                    }
                    Key::Named(NamedKey::Enter) => {
                        if let Some(idx) = (ctx.active_index)() {
                            let picked = ctx.registered_values.read().get(idx).cloned();
                            if let Some(val) = picked {
                                e.prevent_default();
                                ctx.set_value.call(val.clone());
                                ctx.on_select.call(val);
                                ctx.set_open.call(false);
                                ctx.active_index.set(None);
                                return;
                            }
                        }
                        e.prevent_default();
                        let q = (ctx.value)();
                        ctx.on_submit.call(q);
                        ctx.set_open.call(false);
                    }
                    Key::Named(NamedKey::Escape) => {
                        ctx.set_open.call(false);
                        ctx.active_index.set(None);
                    }
                    _ => {}
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Clear`].
#[derive(Props, Clone, PartialEq)]
pub struct ClearProps {
    /// Additional attributes on the clear button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom children (defaults to `"×"`).
    #[props(default)]
    pub children: Option<Element>,
}

/// Button that clears the search query; automatically hidden when the query is empty.
#[component]
pub fn Clear(props: ClearProps) -> Element {
    let mut ctx = use_context::<SearchFieldCtx>();
    if (ctx.value)().is_empty() || (ctx.disabled)() {
        return rsx! {};
    }
    let children = props.children.unwrap_or_else(|| rsx! { "×" });

    rsx! {
        button {
            r#type: "button",
            aria_label: "Clear search",
            onclick: move |_| {
                ctx.set_value.call(String::new());
                ctx.active_index.set(None);
                ctx.on_clear.call(());
            },
            ..props.attributes,
            {children}
        }
    }
}

/// Props for [`Spinner`].
#[derive(Props, Clone, PartialEq)]
pub struct SpinnerProps {
    /// Additional attributes on the loading indicator element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom spinner children.
    #[props(default)]
    pub children: Option<Element>,
}

/// Loading indicator rendered only while `loading` is `true` on [`Root`].
#[component]
pub fn Spinner(props: SpinnerProps) -> Element {
    let ctx = use_context::<SearchFieldCtx>();
    if !(ctx.loading)() {
        return rsx! {};
    }
    rsx! {
        span {
            role: "status",
            aria_label: "Searching",
            ..props.attributes,
            if let Some(ch) = props.children {
                {ch}
            }
        }
    }
}

/// Props for [`Dropdown`].
#[derive(Props, Clone, PartialEq)]
pub struct DropdownProps {
    /// Additional attributes on the listbox dropdown container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Dropdown contents ([`Group`], [`Option()`], [`Empty`]).
    pub children: Element,
}

/// Suggestion dropdown listbox rendered when the search field is open.
#[component]
pub fn Dropdown(props: DropdownProps) -> Element {
    let ctx = use_context::<SearchFieldCtx>();
    if !(ctx.open)() {
        return rsx! {};
    }
    let listbox_id = (ctx.listbox_id)();

    rsx! {
        div {
            id: "{listbox_id}",
            role: "listbox",
            "data-state": "open",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional attributes on the group container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Children inside the group.
    pub children: Element,
}

/// Semantic group of suggestions inside [`Dropdown`].
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! {
        div {
            role: "group",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`GroupLabel`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupLabelProps {
    /// Additional attributes on the group label.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Label text or elements.
    pub children: Element,
}

/// Heading label for a [`Group`] of search suggestions.
#[component]
pub fn GroupLabel(props: GroupLabelProps) -> Element {
    rsx! {
        div {
            "data-search-group-label": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Option()`].
#[derive(Props, Clone, PartialEq)]
pub struct OptionProps {
    /// Value emitted to `on_select` and inserted into the search input when chosen.
    pub value: String,
    /// Optional extra searchable keywords for built-in filtering.
    #[props(default)]
    pub keywords: Option<String>,
    /// Whether this suggestion is disabled.
    #[props(default = false)]
    pub disabled: bool,
    /// Additional attributes on the option element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Rendered suggestion label/content.
    pub children: Element,
}

/// Individual selectable suggestion inside [`Dropdown`].
#[component]
pub fn Option(props: OptionProps) -> Element {
    let mut ctx = use_context::<SearchFieldCtx>();
    let query = (ctx.value)().trim().to_lowercase();
    let val_lower = props.value.to_lowercase();
    let kw_lower = props.keywords.as_deref().unwrap_or("").to_lowercase();

    let visible = !ctx.auto_filter
        || query.is_empty()
        || val_lower.contains(&query)
        || kw_lower.contains(&query);

    let val_for_reg = props.value.clone();
    let val_for_drop = props.value.clone();
    use_effect(move || {
        let mut regs = ctx.registered_values.write();
        if visible {
            if !regs.contains(&val_for_reg) {
                regs.push(val_for_reg.clone());
            }
        } else {
            regs.retain(|v| v != &val_for_reg);
        }
    });
    use_drop(move || {
        ctx.registered_values.write().retain(|v| v != &val_for_drop);
    });

    if !visible {
        return rsx! {};
    }

    let my_idx = ctx
        .registered_values
        .read()
        .iter()
        .position(|v| v == &props.value);
    let is_active = my_idx.is_some() && (ctx.active_index)() == my_idx;
    let opt_id = my_idx
        .map(|i| format!("{}-opt-{i}", (ctx.root_id)()))
        .unwrap_or_default();
    let select_val = props.value.clone();
    let is_disabled = props.disabled;

    rsx! {
        div {
            id: if opt_id.is_empty() { None } else { Some(opt_id) },
            role: "option",
            aria_selected: if is_active { "true" } else { "false" },
            aria_disabled: is_disabled.then_some("true"),
            "data-highlighted": data_flag(is_active),
            "data-disabled": data_flag(is_disabled),
            onmouseenter: move |_| {
                if !is_disabled {
                    ctx.active_index.set(my_idx);
                }
            },
            onpointerdown: move |e: PointerEvent| {
                e.prevent_default();
                if !is_disabled {
                    ctx.set_value.call(select_val.clone());
                    ctx.on_select.call(select_val.clone());
                    ctx.set_open.call(false);
                    ctx.active_index.set(None);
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
    /// Additional attributes on the empty state container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Empty-state message.
    pub children: Element,
}

/// Empty-state slot shown inside [`Dropdown`] when no suggestions match.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    let ctx = use_context::<SearchFieldCtx>();
    if !ctx.registered_values.read().is_empty() {
        return rsx! {};
    }
    rsx! {
        div {
            "data-search-empty": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Placement of the built-in scope filter relative to the search input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FilterPosition {
    /// Place the scope filter before the input (default).
    #[default]
    Left,
    /// Place the scope filter after the input.
    Right,
}

impl FilterPosition {
    /// Returns the `data-filter-position` string attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// Placement of the search icon relative to the search input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconPosition {
    /// Leading icon on the left side (default).
    #[default]
    Left,
    /// Trailing icon on the right side.
    Right,
    /// Hide the built-in search icon.
    None,
}

impl IconPosition {
    /// Returns the `data-icon-position` string attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::None => "none",
        }
    }
}

/// Visual integration style for the scope filter inside [`Control`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScopeStyle {
    /// Full-height flush attached segment with a subtle divider (default).
    #[default]
    Attached,
    /// Completely borderless/transparent inline trigger that blends into the search bar.
    Seamless,
    /// Compact inner pill badge inside the control.
    Pill,
}

impl ScopeStyle {
    /// Returns the `data-scope-style` attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Attached => "attached",
            Self::Seamless => "seamless",
            Self::Pill => "pill",
        }
    }
}

/// Props for [`Shortcut`].
#[derive(Props, Clone, PartialEq)]
pub struct ShortcutProps {
    /// Additional attributes on the `<kbd>` shortcut hint.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Shortcut label (e.g. `"Ctrl K"` or `"⌘K"`).
    pub children: Element,
}

/// Optional keyboard shortcut hint (`<kbd>`) composable anywhere inside [`Control`]
/// (e.g. before a right-attached scope filter, at the end, or omitted entirely).
#[component]
pub fn Shortcut(props: ShortcutProps) -> Element {
    rsx! {
        kbd {
            "data-search-shortcut": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`ScopeCombobox`].
#[derive(Props, Clone, PartialEq)]
pub struct ScopeComboboxProps {
    /// List of available search scopes (e.g. `["All Fields", "Movies", "Music", "Subtitles"]`).
    pub scopes: Vec<String>,
    /// Placement side (`Left` or `Right`). Defaults to [`FilterPosition::Left`].
    #[props(default)]
    pub position: FilterPosition,
    /// Visual integration style (`Attached`, `Seamless`, or `Pill`). Defaults to [`ScopeStyle::Attached`].
    #[props(default)]
    pub style: ScopeStyle,
    /// Whether to show a search input inside the scope popover (`true` = searchable combobox, `false` = custom anchored dropdown).
    #[props(default = true)]
    pub searchable: bool,
    /// Optional leading icon inside the scope trigger button (e.g. a sliders/filter icon).
    #[props(default)]
    pub leading_icon: Option<Element>,
    /// Placeholder text inside the scope filter search input.
    #[props(default = "Filter scope...".to_string())]
    pub search_placeholder: String,
    /// Accessible label for the scope combobox trigger.
    #[props(default = "Select search scope".to_string())]
    pub aria_label: String,
    /// Additional attributes on the scope combobox wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Custom anchored scope dropdown / searchable combobox that sits flush (`Attached`), `Seamless`, or `Pill` on the Left or Right without native `<select>` positioning quirks.
#[component]
pub fn ScopeCombobox(props: ScopeComboboxProps) -> Element {
    let ctx = use_context::<SearchFieldCtx>();
    let mut scope_open = use_signal(|| false);
    let mut filter_q = use_signal(String::new);
    let mut active_idx = use_signal(|| None::<usize>);
    let current =
        (ctx.scope)().unwrap_or_else(|| props.scopes.first().cloned().unwrap_or_default());
    let disabled = (ctx.disabled)();
    let q = filter_q().trim().to_lowercase();
    let filtered: Vec<String> = props
        .scopes
        .iter()
        .filter(|s| !props.searchable || q.is_empty() || s.to_lowercase().contains(&q))
        .cloned()
        .collect();
    let filtered_for_key = filtered.clone();
    let filtered_for_input = filtered.clone();

    rsx! {
        div {
            "data-search-scope-combobox": "true",
            "data-filter-position": props.position.as_str(),
            "data-scope-style": props.style.as_str(),
            "data-state": if scope_open() { "open" } else { "closed" },
            onkeydown: move |e: KeyboardEvent| {
                let len = filtered_for_key.len();
                match e.key() {
                    Key::Named(NamedKey::Escape) if scope_open() => {
                        e.prevent_default();
                        scope_open.set(false);
                        active_idx.set(None);
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        e.prevent_default();
                        if !scope_open() {
                            scope_open.set(true);
                        }
                        if len > 0 {
                            let next = match active_idx() {
                                Some(i) => (i + 1) % len,
                                None => 0,
                            };
                            active_idx.set(Some(next));
                        }
                    }
                    Key::Named(NamedKey::ArrowUp) if scope_open() => {
                        e.prevent_default();
                        if len > 0 {
                            let next = match active_idx() {
                                Some(0) | None => len - 1,
                                Some(i) => i - 1,
                            };
                            active_idx.set(Some(next));
                        }
                    }
                    Key::Named(NamedKey::Enter) if scope_open() => {
                        if let Some(i) = active_idx() {
                            if let Some(pick) = filtered_for_key.get(i).cloned() {
                                e.prevent_default();
                                ctx.set_scope.call(Some(pick));
                                filter_q.set(String::new());
                                active_idx.set(None);
                                scope_open.set(false);
                            }
                        }
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            button {
                r#type: "button",
                role: if props.searchable { "combobox" } else { "button" },
                aria_haspopup: "listbox",
                aria_label: "{props.aria_label}",
                aria_expanded: if scope_open() { "true" } else { "false" },
                disabled,
                "data-search-scope-trigger": "true",
                onclick: move |_| {
                    let next = !scope_open();
                    scope_open.set(next);
                    if !next {
                        active_idx.set(None);
                    }
                },
                if let Some(icon) = props.leading_icon {
                    span { aria_hidden: "true", "data-search-scope-icon": "true", {icon} }
                }
                span { "{current}" }
                span { aria_hidden: "true", "data-search-scope-chevron": "true", "▾" }
            }
            if scope_open() {
                div {
                    role: "listbox",
                    "data-search-scope-popup": "true",
                    if props.searchable {
                        input {
                            r#type: "search",
                            placeholder: "{props.search_placeholder}",
                            value: "{filter_q}",
                            oninput: move |e: FormEvent| {
                                filter_q.set(e.value());
                                active_idx.set(None);
                            },
                            onkeydown: move |e: KeyboardEvent| {
                                if e.key() == Key::Named(NamedKey::Enter) {
                                    if let Some(pick) = active_idx()
                                        .and_then(|i| filtered_for_input.get(i).cloned())
                                        .or_else(|| filtered_for_input.first().cloned())
                                    {
                                        e.prevent_default();
                                        ctx.set_scope.call(Some(pick));
                                        filter_q.set(String::new());
                                        active_idx.set(None);
                                        scope_open.set(false);
                                    }
                                }
                            },
                            "data-search-scope-input": "true",
                        }
                    }
                    for (idx, item) in filtered.into_iter().enumerate() {
                        {
                            let is_sel = item == current;
                            let is_hl = active_idx() == Some(idx);
                            let pick = item.clone();
                            rsx! {
                                button {
                                    key: "scb-{item}",
                                    r#type: "button",
                                    role: "option",
                                    aria_selected: if is_sel { "true" } else { "false" },
                                    "data-selected": data_flag(is_sel),
                                    "data-highlighted": data_flag(is_hl),
                                    "data-search-scope-option": "true",
                                    onclick: move |_| {
                                        ctx.set_scope.call(Some(pick.clone()));
                                        filter_q.set(String::new());
                                        active_idx.set(None);
                                        scope_open.set(false);
                                    },
                                    "{item}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_field_renders_combobox_scope_loading_and_dropdown_options() {
        #[component]
        fn App() -> Element {
            rsx! {
                Root {
                    default_value: "vlc".to_string(),
                    default_open: true,
                    default_scope: Some("Media".to_string()),
                    loading: true,
                    Control {
                        Scope { scopes: vec!["All".into(), "Media".into(), "Playlists".into()] }
                        Input { placeholder: "Search library..." }
                        Spinner {}
                        Clear {}
                    }
                    Dropdown {
                        Group {
                            GroupLabel { "Matches" }
                            Option { value: "VLC 4K Demo.mkv".to_string(), "VLC 4K Demo.mkv" }
                            Option { value: "Podcast.mp3".to_string(), "Podcast.mp3" }
                        }
                    }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"role="search""#));
        assert!(html.contains(r#"role="combobox""#));
        assert!(html.contains(r#"role="listbox""#));
        assert!(html.contains(r#"role="status""#));
        assert!(html.contains("VLC 4K Demo.mkv"));
        // Auto-filter hides non-matching option "Podcast.mp3" for query "vlc"
        assert!(!html.contains("Podcast.mp3"));
        assert!(html.contains("Clear search"));
    }
}
