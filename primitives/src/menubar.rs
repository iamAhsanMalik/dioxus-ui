//! Defines the [`Root`] component and its sub-components.

use dioxus_core::prelude::*;

use crate::{
    collection::{
        collection_item, use_collection_provider, use_deferred_collection_focus, use_item,
        CollectionPlacement, CollectionState,
    },
    use_animated_open, use_id_or, use_unique_id,
};

#[derive(Clone, Copy)]
struct MenubarContext {
    // Currently open menu index
    open_menu: Signal<Option<usize>>,
    set_open_menu: Callback<Option<usize>>,
    disabled: ReadSignal<bool>,

    // Focus state
    focus: CollectionState,
}

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Whether the menubar is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Whether focus should loop around when reaching the end.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,

    /// Additional attributes to apply to the menubar element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the menubar component.
    pub children: Element,
}

/// # Root
///
/// The `Root` component creates a menu bar that allows users to define multiple grouped dropdowns.
/// Each dropdown menu is represented by a [`Menu`] component with an associated trigger and content.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Menubar;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Menubar::Root {
///             Menubar::Menu { index: 0usize,
///                 Menubar::Trigger { "File" }
///                 Menubar::Popup {
///                     Menubar::Item {
///                         index: 0usize,
///                         value: "new".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "New"
///                     }
///                     Menubar::Item {
///                         index: 1usize,
///                         value: "open".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Open"
///                     }
///                 }
///             }
///             Menubar::Menu { index: 1usize,
///                 Menubar::Trigger { "Edit" }
///                 Menubar::Popup {
///                     Menubar::Item {
///                         index: 0usize,
///                         value: "cut".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Cut"
///                     }
///                     Menubar::Item {
///                         index: 1usize,
///                         value: "copy".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Copy"
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Root`] component defines the following data attributes you can use to control styling:
/// - `data-disabled`: Indicates if the menubar is disabled. Values are `true` or `false`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let mut open_menu = use_signal(|| None);
    let set_open_menu = use_callback(move |idx| open_menu.set(idx));

    let focus = use_collection_provider(props.roving_loop);
    let mut ctx = use_context_provider(|| MenubarContext {
        open_menu,
        set_open_menu,
        disabled: props.disabled,
        focus,
    });
    use_effect(move || {
        let index = ctx.focus.focused_index();
        if ctx.open_menu.peek().is_some() {
            ctx.set_open_menu.call(index);
        }
    });

    rsx! {
        div {
            role: "menubar",
            "data-disabled": (props.disabled)(),
            tabindex: (!ctx.focus.any_focused()).then_some("0"),
            // If the menu receives focus, focus the most recently focused menu item.
            onfocus: move |_| {
                ctx.focus.set_focus(Some(ctx.focus.recent_focus_or_default()));
            },

            ..props.attributes,

            {props.children}
        }
    }
}

#[derive(Clone, Copy)]
struct MenubarMenuContext {
    index: ReadSignal<usize>,
    focus: CollectionState,
    is_open: Memo<bool>,
    disabled: ReadSignal<bool>,
    initial_focus: Signal<Option<CollectionPlacement>>,
}

impl MenubarMenuContext {
    fn focus_next(&mut self) {
        self.focus.focus_next();
    }

    fn focus_prev(&mut self) {
        self.focus.focus_prev();
    }
}

/// The props for the [`Menu`] component.
#[derive(Props, Clone, PartialEq)]
pub struct MenuProps {
    /// The index of this menu in the menubar. This is used to define the focus order for keyboard navigation.
    pub index: ReadSignal<usize>,

    /// Whether this menu is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Additional attributes to apply to the menu element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the menu component.
    pub children: Element,
}

/// # Menu
///
/// The `Menu` component represents a single menu within a menubar. It contains a [`Trigger`]
/// to open the menu and a [`Popup`] that holds the menu items. Each menu must define an index
/// to establish its position within the menubar.
///
/// This must be used inside a [`Root`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Menubar;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Menubar::Root {
///             Menubar::Menu { index: 0usize,
///                 Menubar::Trigger { "File" }
///                 Menubar::Popup {
///                     Menubar::Item {
///                         index: 0usize,
///                         value: "new".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "New"
///                     }
///                     Menubar::Item {
///                         index: 1usize,
///                         value: "open".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Open"
///                     }
///                 }
///             }
///             Menubar::Menu { index: 1usize,
///                 Menubar::Trigger { "Edit" }
///                 Menubar::Popup {
///                     Menubar::Item {
///                         index: 0usize,
///                         value: "cut".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Cut"
///                     }
///                     Menubar::Item {
///                         index: 1usize,
///                         value: "copy".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Copy"
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Menu`] component defines the following data attributes you can use to control styling:
/// - `data-state`: Indicates if the menu is open or closed. Values are `open` or `closed`.
/// - `data-disabled`: Indicates if the menu is disabled. Values are `true` or `false`.
#[component]
pub fn Menu(props: MenuProps) -> Element {
    let mut ctx: MenubarContext = use_context();
    let is_open = use_memo(move || (ctx.open_menu)() == Some(props.index.cloned()));
    let focus = use_collection_provider(ctx.focus.loop_signal());
    let initial_focus = use_signal(|| None);
    let disabled = move || (ctx.disabled)() || (props.disabled)();

    let mut menu_ctx = use_context_provider(|| MenubarMenuContext {
        index: props.index,
        focus,
        is_open,
        disabled: props.disabled,
        initial_focus,
    });

    use_effect(move || {
        if !is_open() {
            menu_ctx.focus.clear_focus();
            menu_ctx.initial_focus.set(None);
        }
    });

    rsx! {
        div {
            role: "none",
            "data-state": if is_open() { "open" } else { "closed" },
            "data-disabled": (ctx.disabled)() || (props.disabled)(),

            onkeydown: move |event: Event<KeyboardData>| {
                match event.key() {
                    Key::Named(NamedKey::Enter) if !disabled() => {
                        ctx.set_open_menu.call((!is_open()).then(&*props.index));
                    }
                    Key::Named(NamedKey::Escape) => ctx.set_open_menu.call(None),
                    Key::Named(NamedKey::ArrowLeft) => ctx.focus.focus_prev(),
                    Key::Named(NamedKey::ArrowRight) => ctx.focus.focus_next(),
                    Key::Named(NamedKey::ArrowDown) if !disabled() => {
                        if !is_open() {
                            menu_ctx.initial_focus.set(Some(CollectionPlacement::First));
                            ctx.set_open_menu.call(Some(props.index.cloned()));
                        } else {
                            menu_ctx.focus_next();
                        }
                    },
                    Key::Named(NamedKey::ArrowUp) if !disabled() => {
                        if is_open() {
                            menu_ctx.focus_prev();
                        } else {
                            menu_ctx.initial_focus.set(Some(CollectionPlacement::Last));
                            ctx.set_open_menu.call(Some(props.index.cloned()));
                        }
                    },
                    Key::Named(NamedKey::Home) => ctx.focus.focus_first(),
                    Key::Named(NamedKey::End) => ctx.focus.focus_last(),
                    _ => return,
                }
                event.prevent_default();
            },

            ..props.attributes,
            {props.children}
        }
    }
}

/// The props for the [`Trigger`] component.
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional attributes to apply to the trigger element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the trigger component.
    pub children: Element,
}

/// # Trigger
///
/// The `Trigger` component is a button that opens and closes a [`Menu`] when clicked.
///
/// This must be used inside a [`Menu`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Menubar;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Menubar::Root {
///             Menubar::Menu { index: 0usize,
///                 Menubar::Trigger { "File" }
///                 Menubar::Popup {
///                     Menubar::Item {
///                         index: 0usize,
///                         value: "new".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "New"
///                     }
///                     Menubar::Item {
///                         index: 1usize,
///                         value: "open".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Open"
///                     }
///                 }
///             }
///             Menubar::Menu { index: 1usize,
///                 Menubar::Trigger { "Edit" }
///                 Menubar::Popup {
///                     Menubar::Item {
///                         index: 0usize,
///                         value: "cut".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Cut"
///                     }
///                     Menubar::Item {
///                         index: 1usize,
///                         value: "copy".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Copy"
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx: MenubarContext = use_context();
    let menu_ctx: MenubarMenuContext = use_context();
    let disabled = move || (ctx.disabled)() || (menu_ctx.disabled)();
    // The menu's trigger is the focusable element, so it registers the menu in
    // the parent menubar collection.
    let item = use_item(collection_item(ctx.focus, menu_ctx.index).disabled(disabled));
    let onmounted = item.onmounted();
    let is_open = menu_ctx.is_open;
    let index = menu_ctx.index;
    let is_focused = move || item.focused() && !menu_ctx.focus.any_focused();

    rsx! {
        button {
            r#type: "button",
            aria_haspopup: "menu",
            aria_expanded: if is_open() { "true" } else { "false" },
            onmounted,
            onpointerup: move |_| {
                if !disabled() {
                    let new_open = if is_open() { None } else { Some(index.cloned()) };
                    ctx.set_open_menu.call(new_open);
                    ctx.focus.set_focus(Some(index.cloned()));
                }
            },
            onmouseenter: move |_| {
                if !disabled() && (ctx.open_menu)().is_some() {
                    ctx.focus.set_focus(Some(index.cloned()));
                }
            },
            onblur: move |_| {
                if is_focused() {
                    ctx.focus.clear_focus();
                    ctx.set_open_menu.call(None);
                }
            },
            r#type: "button",
            role: "menuitem",
            tabindex: if is_focused() { "0" } else { "-1" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// The props for the [`Popup`] component.
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// The id of the content element.
    pub id: ReadSignal<Option<String>>,
    /// Additional attributes to apply to the content element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the content component.
    pub children: Element,
}

/// # Popup
///
/// The `Popup` component defines the content of a [`Menu`]. It will only be rendered if the menu is open.
///
/// This must be used inside a [`Menu`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Menubar;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Menubar::Root {
///             Menubar::Menu { index: 0usize,
///                 Menubar::Trigger { "File" }
///                 Menubar::Popup {
///                     Menubar::Item {
///                         index: 0usize,
///                         value: "new".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "New"
///                     }
///                     Menubar::Item {
///                         index: 1usize,
///                         value: "open".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Open"
///                     }
///                 }
///             }
///             Menubar::Menu { index: 1usize,
///                 Menubar::Trigger { "Edit" }
///                 Menubar::Popup {
///                     Menubar::Item {
///                         index: 0usize,
///                         value: "cut".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Cut"
///                     }
///                     Menubar::Item {
///                         index: 1usize,
///                         value: "copy".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Copy"
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Popup`] component defines the following data attributes you can use to control styling:
/// - `data-state`: Indicates if the menu is open or closed. Values are `open` or `closed`.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let menu_ctx: MenubarMenuContext = use_context();

    let unique_id = use_unique_id();
    let id = use_id_or(unique_id, props.id);

    let animated = use_animated_open(menu_ctx.is_open);
    use_deferred_collection_focus(menu_ctx.focus, menu_ctx.initial_focus, move || {
        animated.render()
    });

    rsx! {
        if animated.render() {
            div {
                id,
                role: "menu",
                "data-state": if (menu_ctx.is_open)() { "open" } else { "closed" },
                onmounted: move |evt| animated.onmounted(evt.data()),
                ..props.attributes,
                {props.children}
            }
        }
    }
}

/// The props for the [`Item`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// The index of this item within the [`Popup`]. This is used to define the focus order for keyboard navigation.
    pub index: ReadSignal<usize>,

    /// The value associated with this menu item. This value will be passed to the [`Self::on_select`] callback when the item is selected.
    pub value: String,

    /// Whether this menu item is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Callback fired when the item is selected. The [`Self::value`] will be passed as an argument.
    #[props(default)]
    pub on_select: Callback<String>,

    /// Additional attributes to apply to the item element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the item component.
    pub children: Element,
}

/// # Item
///
/// The `Item` component represents a selectable item within a menu. In addition to calling the
/// [`ItemProps::on_select`] callback, the menu will close when the item is selected.
///
/// This must be used inside a [`Popup`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Menubar;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Menubar::Root {
///             Menubar::Menu { index: 0usize,
///                 Menubar::Trigger { "File" }
///                 Menubar::Popup {
///                     Menubar::Item {
///                         index: 0usize,
///                         value: "new".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "New"
///                     }
///                     Menubar::Item {
///                         index: 1usize,
///                         value: "open".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Open"
///                     }
///                 }
///             }
///             Menubar::Menu { index: 1usize,
///                 Menubar::Trigger { "Edit" }
///                 Menubar::Popup {
///                     Menubar::Item {
///                         index: 0usize,
///                         value: "cut".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Cut"
///                     }
///                     Menubar::Item {
///                         index: 1usize,
///                         value: "copy".to_string(),
///                         on_select: move |value| {
///                             tracing::info!("Selected value: {}", value);
///                         },
///                         "Copy"
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Item`] component defines the following data attributes you can use to control styling:
/// - `data-disabled`: Indicates if the item is disabled. Values are `true` or `false`.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx: MenubarContext = use_context();
    let mut menu_ctx: MenubarMenuContext = use_context();

    let disabled = move || (ctx.disabled)() || (props.disabled)();
    let item = use_item(collection_item(menu_ctx.focus, props.index).disabled(disabled));
    let focused = move || item.focused() && (menu_ctx.is_open)();

    let onmounted = item.onmounted();

    rsx! {
        div {
            role: "menuitem",
            "data-disabled": disabled(),
            tabindex: if focused() { "0" } else { "-1" },

            onpointerdown: {
                let value = props.value.clone();
                move |_| {
                    if !disabled() {
                        props.on_select.call(value.clone());
                        ctx.set_open_menu.call(None);
                    }
                }
            },

            onkeydown: {
                let value = props.value.clone();
                move |event: Event<KeyboardData>| {
                    if event.key() == Key::Named(NamedKey::Enter) || event.key() == Key::Character(" ".to_string()) {
                        if !disabled() {
                            props.on_select.call(value.clone());
                            ctx.set_open_menu.call(None);
                        }
                        event.prevent_default();
                        event.stop_propagation();
                    }
                }
            },

            onmounted,

            onblur: move |_| {
                if focused() {
                    menu_ctx.focus.clear_focus();
                    ctx.focus.clear_focus();
                    ctx.set_open_menu.call(None);
                }
            },

            ..props.attributes,
            {props.children}
        }
    }
}
