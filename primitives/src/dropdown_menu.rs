//! Defines the [`Root`] component and its subcomponents.

use std::rc::Rc;

use crate::{
    collection::{collection_item, use_collection_provider, use_item, CollectionState},
    merge_attributes, use_animated_open, use_controlled, use_id_or, use_unique_id,
};
use dioxus_attributes::attributes;
use dioxus_core::prelude::*;

#[derive(Clone, Copy)]
struct DropdownMenuContext {
    // State
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,

    // Focus state
    focus: CollectionState,

    // Unique ID for the trigger button
    trigger_id: Signal<String>,
}

/// The props for the [`Root`] component
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Whether the dropdown menu is open. If not provided, the component will be uncontrolled and use `default_open`.
    pub open: ReadSignal<Option<bool>>,

    /// Default open state if the component is not controlled.
    #[props(default)]
    pub default_open: bool,

    /// Callback when the open state changes. This is called when the dropdown menu is opened or closed.
    #[props(default)]
    pub on_open_change: Callback<bool>,

    /// Whether the dropdown menu is disabled. If true, the menu will not open and items will not be selectable.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Whether focus should loop around when reaching the end.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,

    /// Additional attributes to apply to the dropdown menu element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the dropdown menu, which should include a [`Trigger`] and a [`Popup`].
    pub children: Element,
}

/// # Root
///
/// The `Root` component is a container for a [`Popup`] component activated by a [`Trigger`] component.
///
/// ## Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Menu;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Menu::Root { default_open: false,
///             Menu::Trigger { "Open Menu" }
///             Menu::Popup {
///                 Menu::Item::<String> {
///                     value: "edit".to_string(),
///                     index: 0usize,
///                     on_select: move |value| {
///                         tracing::info!("Selected: {}", value);
///                     },
///                     "Edit"
///                 }
///                 Menu::Item::<String> {
///                     value: "undo".to_string(),
///                     index: 1usize,
///                     disabled: true,
///                     on_select: move |value| {
///                         tracing::info!("Selected: {}", value);
///                     },
///                     "Undo"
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
/// - `data-state`: Indicates the current state of the dropdown menu. values are `open` or `closed`.
/// - `data-disabled`: Indicates if the dropdown menu is disabled. values are `true` or `false`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);

    let disabled = props.disabled;
    let trigger_id = use_unique_id();
    let focus = use_collection_provider(props.roving_loop);
    let mut ctx = use_context_provider(|| DropdownMenuContext {
        open,
        set_open,
        disabled,
        focus,
        trigger_id,
    });

    let mut had_focus = use_signal(|| false);
    use_effect(move || {
        let focused = focus.any_focused();
        if focused {
            had_focus.set(true);
            if !*ctx.open.peek() {
                (ctx.set_open)(true);
            }
        } else if had_focus() {
            had_focus.set(false);
            if *ctx.open.peek() {
                (ctx.set_open)(false);
            }
        }
    });

    // Handle escape key to close the menu
    let handle_keydown = move |event: Event<KeyboardData>| {
        if disabled() {
            return;
        }
        match event.key() {
            Key::Named(NamedKey::Enter) => {
                if !(ctx.open)() {
                    ctx.set_open.call(true);
                } else {
                    return;
                }
            }
            Key::Named(NamedKey::Escape) => ctx.set_open.call(false),
            Key::Named(NamedKey::ArrowDown) => {
                ctx.focus.focus_next();
            }
            Key::Named(NamedKey::ArrowUp) => {
                if open() {
                    ctx.focus.focus_prev();
                }
            }
            Key::Named(NamedKey::Home) => ctx.focus.focus_first(),
            Key::Named(NamedKey::End) => ctx.focus.focus_last(),
            _ => return,
        }
        event.prevent_default();
    };

    rsx! {
        div {
            "data-state": if open() { "open" } else { "closed" },
            "data-disabled": (props.disabled)(),
            onkeydown: handle_keydown,
            ..props.attributes,
            {props.children}
        }
    }
}

/// The props for the [`Trigger`] component
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Render the trigger element as a custom component/element.
    #[props(default)]
    pub r#as: Option<Callback<Vec<Attribute>, Element>>,

    /// Additional attributes to apply to the trigger element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the trigger
    pub children: Element,
}

/// # Trigger
///
/// The trigger button for the parent [`Root`]. This button toggles the visibility of the [`Popup`].
///
/// This must be used inside a [`Root`] component.
///
/// ## Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Menu;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Menu::Root { default_open: false,
///             Menu::Trigger { "Open Menu" }
///             Menu::Popup {
///                 Menu::Item::<String> {
///                     value: "edit".to_string(),
///                     index: 0usize,
///                     on_select: move |value| {
///                         tracing::info!("Selected: {}", value);
///                     },
///                     "Edit"
///                 }
///                 Menu::Item::<String> {
///                     value: "undo".to_string(),
///                     index: 1usize,
///                     disabled: true,
///                     on_select: move |value| {
///                         tracing::info!("Selected: {}", value);
///                     },
///                     "Undo"
///                 }
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Trigger`] component defines the following data attributes you can use to control styling:
/// - `data-state`: Indicates the current state of the dropdown menu. values are `open` or `closed`.
/// - `data-disabled`: Indicates if the dropdown menu is disabled. values are `true` or `false`.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx: DropdownMenuContext = use_context();
    let mut element = use_signal(|| None::<Rc<MountedData>>);

    let open = ctx.open;
    let disabled = ctx.disabled;
    let data_state = if open() { "open" } else { "closed" };

    let base = attributes!(button {
        id: ctx.trigger_id,
        r#type: "button",
        "data-state": data_state,
        "data-disabled": disabled,
        disabled: disabled,
        "aria-expanded": open,
        "aria-haspopup": "menu",
        onmounted: move |e: MountedEvent| {
            element.set(Some(e.data()));
        },
        onclick: move |_| {
            if disabled() {
                return;
            }

            let new_open = !open();
            ctx.set_open.call(new_open);

            // Focus the element on click. Safari does not do this automatically.
            // https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#clicking_and_focus
            if let Some(data) = element() {
                spawn(async move {
                    _ = data.set_focus(true).await;
                });
            }
        },
        onblur: move |_| {
            if !ctx.focus.any_focused() {
                ctx.focus.clear_focus();
                ctx.set_open.call(false);
            }
        },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    if let Some(dynamic) = props.r#as {
        dynamic.call(merged)
    } else {
        rsx! {
            button {
                ..merged,
                {props.children}
            }
        }
    }
}

/// The props for the [`Popup`] component
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// The ID of the dropdown menu content element. If not provided, a unique ID will be generated.
    pub id: ReadSignal<Option<String>>,
    /// Additional attributes to apply to the dropdown menu content element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the dropdown menu content, which should include one or more [`Item`] components.
    pub children: Element,
}

/// # Trigger
///
/// The contents of a [`Root`]. The component will only be rendered when the parent [`Root`] is open (as control by the [`Trigger`]).
///
/// This must be used inside a [`Root`] component.
///
/// ## Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Menu;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Menu::Root { default_open: false,
///             Menu::Trigger { "Open Menu" }
///             Menu::Popup {
///                 Menu::Item::<String> {
///                     value: "edit".to_string(),
///                     index: 0usize,
///                     on_select: move |value| {
///                         tracing::info!("Selected: {}", value);
///                     },
///                     "Edit"
///                 }
///                 Menu::Item::<String> {
///                     value: "undo".to_string(),
///                     index: 1usize,
///                     disabled: true,
///                     on_select: move |value| {
///                         tracing::info!("Selected: {}", value);
///                     },
///                     "Undo"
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
/// - `data-state`: Indicates the current state of the dropdown menu. values are `open` or `closed`.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let mut ctx: DropdownMenuContext = use_context();

    let unique_id = use_unique_id();
    let id = use_id_or(unique_id, props.id);
    let animated = use_animated_open(ctx.open);

    rsx! {
        if animated.render() {
            div {
                id,
                role: "menu",
                aria_labelledby: "{ctx.trigger_id}",
                "data-state": if (ctx.open)() { "open" } else { "closed" },
                onmounted: move |evt| animated.onmounted(evt.data()),
                onpointerdown: move |event| {
                    // The user is starting a click inside the dropdown menu.
                    // Prevent the blur event from occurring during pointerdown,
                    // to keep the dropdown menu open until pointerup happens,
                    // thus enabling onclick/onselect events to fire.
                    event.prevent_default();
                    event.stop_propagation();
                },
                ..props.attributes,
                {props.children}
            }
            if crate::dom::needs_rsx_outside_dismiss_backdrop() && (ctx.open)() {
                div {
                    role: "presentation",
                    aria_hidden: "true",
                    "data-dx-dismiss-backdrop": "true",
                    style: "position: fixed; inset: 0; background: transparent; z-index: 40;",
                    onclick: move |_| {
                        ctx.focus.clear_focus();
                        ctx.set_open.call(false);
                    },
                }
            }
        }
    }
}

/// The props for the [`Item`] component
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps<T: Clone + PartialEq + 'static> {
    /// The value of the item, which will be passed to the `on_select` callback when clicked.
    pub value: ReadSignal<T>,
    /// The index of the item within the [`Popup`]. This is used to order the items for keyboard navigation.
    pub index: ReadSignal<usize>,

    /// Whether the item is disabled. If true, the item will not be clickable and will not respond to keyboard events.
    /// Defaults to false.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// The callback function that will be called when the item is selected. The value of the item will be passed as an argument.
    #[props(default)]
    pub on_select: Callback<T>,

    /// Additional attributes to apply to the item element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the item, which will be rendered inside the item element.
    pub children: Element,
}

/// # Trigger
///
/// An item within a [`Popup`]. This component represents an individual selectable item in the dropdown menu.
///
/// This must be used inside a [`Root`] component.
///
/// ## Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Menu;
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Menu::Root { default_open: false,
///             Menu::Trigger { "Open Menu" }
///             Menu::Popup {
///                 Menu::Item::<String> {
///                     value: "edit".to_string(),
///                     index: 0usize,
///                     on_select: move |value| {
///                         tracing::info!("Selected: {}", value);
///                     },
///                     "Edit"
///                 }
///                 Menu::Item::<String> {
///                     value: "undo".to_string(),
///                     index: 1usize,
///                     disabled: true,
///                     on_select: move |value| {
///                         tracing::info!("Selected: {}", value);
///                     },
///                     "Undo"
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
/// - `data-disabled`: Indicates whether the item is disabled. Values are `true` or `false`.
#[component]
pub fn Item<T: Clone + PartialEq + 'static>(props: ItemProps<T>) -> Element {
    let mut ctx: DropdownMenuContext = use_context();

    let disabled = move || (ctx.disabled)() || (props.disabled)();
    let item = use_item(collection_item(ctx.focus, props.index).disabled(disabled));
    let focused = move || item.focused();
    let onmounted = item.onmounted();

    rsx! {
        div {
            role: "menuitem",
            "data-disabled": disabled(),
            aria_disabled: disabled().then_some("true"),
            "data-highlighted": focused(),
            tabindex: if focused() { "0" } else { "-1" },

            onclick: move |e: Event<MouseData>| {
                e.stop_propagation();
                if !disabled() {
                    props.on_select.call((props.value)());
                    ctx.set_open.call(false);
                }
            },

            onkeydown: move |event: Event<KeyboardData>| {
                if event.key() == Key::Named(NamedKey::Enter) || event.key() == Key::Character(" ".to_string()) {
                    if !disabled() {
                        props.on_select.call((props.value)());
                        ctx.set_open.call(false);
                    }
                    event.prevent_default();
                    event.stop_propagation();
                }
            },

            onmounted,

            onblur: move |_| {
                if focused() {
                    ctx.focus.clear_focus();
                }
            },

            ..props.attributes,
            {props.children}
        }
    }
}
