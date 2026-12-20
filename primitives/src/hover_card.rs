//! Defines the [`Root`] component and its subcomponents.

use crate::{
    use_animated_open, use_controlled, use_global_escape_listener, use_id_or, use_unique_id,
    ContentAlign, ContentSide,
};
use dioxus_core::prelude::*;

#[derive(Clone)]
struct HoverCardCtx {
    // State
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,

    // ARIA attributes
    content_id: Signal<String>,
}

/// The props for the [`Root`] component
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Whether the hover card is open
    pub open: ReadSignal<Option<bool>>,

    /// Default open state
    #[props(default)]
    pub default_open: bool,

    /// Callback when open state changes
    #[props(default)]
    pub on_open_change: Callback<bool>,

    /// Whether the hover card is disabled
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Additional attributes for the hover card
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the hover card
    pub children: Element,
}

/// # Root
///
/// The `Root` component wraps a [`Trigger`] and a [`Popup`]. It provides a way to show additional information when hovering over an element.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::{
///     ContentAlign, ContentSide,
///     HoverCard,
/// };
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         HoverCard::Root {
///             HoverCard::Trigger {
///                 i { "Dioxus" }
///             }
///             HoverCard::Popup {
///                 side: ContentSide::Bottom,
///                 div {
///                     padding: "1rem",
///                     "Dioxus is"
///                     i { " the " }
///                     "Rust framework for building fullstack web, desktop, and mobile apps. Iterate with live hotreloading, add server functions, and deploy in record time."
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
/// - `data-state`: Indicates the current state of the hover card. Values are `open` or `closed`.
/// - `data-disabled`: Indicates whether the item is disabled. Values are `true` or `false`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    // Generate a unique ID for the hover card content
    let content_id = use_unique_id();

    use_context_provider(|| HoverCardCtx {
        open,
        set_open,
        disabled: props.disabled,
        content_id,
    });

    rsx! {
        div {
            "data-state": if open() { "open" } else { "closed" },
            "data-disabled": (props.disabled)(),
            ..props.attributes,

            {props.children}
        }
    }
}

/// The props for the [`Trigger`] component
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Optional ID for the trigger element
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Additional attributes for the hover card trigger
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the hover card trigger
    pub children: Element,
}

/// # Trigger
///
/// The [`Trigger`] component triggers the [`Popup`] to appear when hovered or focused.
///
/// This component must be used inside a [`Root`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::{
///     ContentAlign, ContentSide,
///     HoverCard,
/// };
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         HoverCard::Root {
///             HoverCard::Trigger {
///                 i { "Dioxus" }
///             }
///             HoverCard::Popup {
///                 side: ContentSide::Bottom,
///                 div {
///                     padding: "1rem",
///                     "Dioxus is"
///                     i { " the " }
///                     "Rust framework for building fullstack web, desktop, and mobile apps. Iterate with live hotreloading, add server functions, and deploy in record time."
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx: HoverCardCtx = use_context();

    // Generate a unique ID for the trigger
    let trigger_id = use_unique_id();

    // Use use_id_or to handle the ID
    let id = use_id_or(trigger_id, props.id);

    // Handle mouse events
    let open_event = move || {
        if !(ctx.disabled)() {
            ctx.set_open.call(true);
        }
    };

    let close_event = move || {
        if !(ctx.disabled)() {
            ctx.set_open.call(false);
        }
    };

    rsx! {
        div {
            id,
            tabindex: "0", // Make the trigger focusable

            // Mouse events
            onmouseenter: move |_| open_event(),
            onmouseleave: move |_| close_event(),

            // Focus events
            onfocus: move |_| open_event(),
            onblur: move |_| close_event(),

            // ARIA attributes
            role: "button",
            aria_describedby: (ctx.open)().then(|| ctx.content_id.cloned()),

            ..props.attributes,
            {props.children}
        }
    }
}

/// The props for the [`Popup`] component
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Optional ID for the hover card content
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Side of the trigger to place the hover card
    #[props(default = ContentSide::Top)]
    pub side: ContentSide,

    /// Alignment of the hover card relative to the trigger
    #[props(default = ContentAlign::Center)]
    pub align: ContentAlign,

    /// Whether to force the hover card to stay open when hovered
    #[props(default = true)]
    pub force_mount: bool,

    /// Whether pressing Escape closes the hover card. Defaults to `true`.
    #[props(default = true)]
    pub close_on_escape: bool,

    /// Additional attributes for the hover card content
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the hover card content
    pub children: Element,
}

/// # Popup
///
/// The [`Popup`] component defines the content of the parent [`Root`]. It is only rendered when the hover card is open or if [`PopupProps::force_mount`] is set to true.
///
/// This component must be used inside a [`Root`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::{
///     ContentAlign, ContentSide,
///     HoverCard,
/// };
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         HoverCard::Root {
///             HoverCard::Trigger {
///                 i { "Dioxus" }
///             }
///             HoverCard::Popup {
///                 side: ContentSide::Bottom,
///                 div {
///                     padding: "1rem",
///                     "Dioxus is"
///                     i { " the " }
///                     "Rust framework for building fullstack web, desktop, and mobile apps. Iterate with live hotreloading, add server functions, and deploy in record time."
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
/// - `data-state`: Indicates the current state of the hover card. Values are `open` or `closed`.
/// - `data-side`: Indicates the side of the trigger where the hover card is placed. Values are `top`, `right`, `bottom`, or `left`.
/// - `data-align`: Indicates the alignment of the hover card relative to the trigger. Values are `start`, `center`, or `end`.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx: HoverCardCtx = use_context();
    let set_open = ctx.set_open;

    // Call hooks unconditionally before any early return to preserve hook order.
    let id = use_id_or(ctx.content_id, props.id);
    let animated = use_animated_open(ctx.open);

    // Only render if the hover card is open or force_mount is true
    let is_open = (ctx.open)();
    if !is_open && !props.force_mount {
        return rsx!({});
    }

    // Handle mouse events to keep the hover card open when hovered
    let handle_mouse_enter = move |_: Event<MouseData>| {
        if !(ctx.disabled)() {
            ctx.set_open.call(true);
        }
    };

    let handle_mouse_leave = move |_: Event<MouseData>| {
        if !(ctx.disabled)() {
            ctx.set_open.call(false);
        }
    };

    rsx! {
        if is_open && props.close_on_escape {
            HoverCardEscapeGuard { on_escape: move |_| set_open.call(false) }
        }
        if animated.render() {
            div {
                id,
                role: "tooltip",
                "data-state": if is_open { "open" } else { "closed" },
                "data-side": props.side.as_str(),
                "data-align": props.align.as_str(),
                onmounted: move |evt| animated.onmounted(evt.data()),

                // Mouse events to keep the hover card open when hovered
                onmouseenter: handle_mouse_enter,
                onmouseleave: handle_mouse_leave,

                ..props.attributes,
                {props.children}
            }
        }
    }
}

#[component]
fn HoverCardEscapeGuard(on_escape: Callback<()>) -> Element {
    use_global_escape_listener(move || on_escape.call(()));
    rsx! {}
}
