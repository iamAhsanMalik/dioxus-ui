//! Defines the [`Root`] component and its sub-components, which provide contextual information when hovering or focusing on elements.

use crate::{
    merge_attributes, use_animated_open, use_controlled, use_id_or, use_unique_id, ContentAlign,
    ContentSide,
};
use dioxus_attributes::attributes;
use dioxus_core::prelude::*;

#[derive(Clone, Copy)]
struct TooltipCtx {
    // State
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,

    // ARIA attributes
    tooltip_id: Signal<String>,
}

/// The props for the [`Root`] component
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Whether the tooltip is open
    pub open: ReadSignal<Option<bool>>,

    /// Default open state when uncontrolled
    #[props(default)]
    pub default_open: bool,

    /// Callback when open state changes
    #[props(default)]
    pub on_open_change: Callback<bool>,

    /// Whether the tooltip is disabled
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Additional attributes for the tooltip
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the tooltip component, which should include a [`Trigger`] and a [`Popup`].
    pub children: Element,
}

/// # Root
///
/// The `Root` component provides contextual information when users hover or focus on an
/// element. It consists of a [`Trigger`] that activates the tooltip and a [`Popup`]
/// that displays the message.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::{Tooltip, ContentSide};
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Tooltip::Root {
///             Tooltip::Trigger {
///                 "Rich content"
///             }
///             Tooltip::Popup {
///                 side: ContentSide::Left,
///                 style: "width: 200px;",
///                 h4 { style: "margin-top: 0; margin-bottom: 8px;", "Root title" }
///                 p { style: "margin: 0;", "This tooltip contains rich HTML content with styling." }
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Root`] component defines the following data attributes you can use to control styling:
/// - `data-state`: Indicates the current state of the tooltip. Values are `open` or `closed`.
/// - `data-disabled`: Indicates if the tooltip is disabled. Values are `true` or `false`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let tooltip_id = use_unique_id();

    let _ctx = use_context_provider(|| TooltipCtx {
        open,
        set_open,
        disabled: props.disabled,
        tooltip_id,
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
    pub id: Option<String>,

    /// Render the trigger element as a custom component/element.
    #[props(default)]
    pub r#as: Option<Callback<Vec<Attribute>, Element>>,

    /// Allow tapping/clicking the trigger to toggle tooltip visibility (useful on touch devices).
    #[props(default)]
    pub toggle_on_tap: bool,

    /// Additional attributes for the trigger element
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the trigger element
    pub children: Element,
}

/// # Trigger
///
/// The trigger element for the [`Root`] component. When users hover over or focus on this element, the tooltip content will be displayed.
///
/// This must be used inside a [`Root`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::{Tooltip, ContentSide};
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Tooltip::Root {
///             Tooltip::Trigger {
///                 "Rich content"
///             }
///             Tooltip::Popup {
///                 side: ContentSide::Left,
///                 style: "width: 200px;",
///                 h4 { style: "margin-top: 0; margin-bottom: 8px;", "Root title" }
///                 p { style: "margin: 0;", "This tooltip contains rich HTML content with styling." }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx: TooltipCtx = use_context();

    let mut opened_by_focus = use_signal(|| false);

    // Handle mouse events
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

    // Handle focus events
    let handle_focus = move |_: Event<FocusData>| {
        if !(ctx.disabled)() {
            if !(ctx.open)() {
                opened_by_focus.set(true);
            }
            ctx.set_open.call(true);
        }
    };

    let handle_blur = move |_: Event<FocusData>| {
        if !(ctx.disabled)() {
            opened_by_focus.set(false);
            ctx.set_open.call(false);
        }
    };

    // Handle keyboard events
    let handle_keydown = move |event: Event<KeyboardData>| {
        if event.key() == Key::Named(NamedKey::Escape) && (ctx.open)() {
            event.prevent_default();
            opened_by_focus.set(false);
            ctx.set_open.call(false);
        }
    };

    let toggle_on_tap = props.toggle_on_tap;
    let handle_click = move |_: Event<MouseData>| {
        if toggle_on_tap && !(ctx.disabled)() {
            if opened_by_focus() {
                opened_by_focus.set(false);
            } else {
                ctx.set_open.call(!(ctx.open)());
            }
        }
    };

    let base = attributes!(div {
        id: props.id.clone(),
        tabindex: "0",
        "data-toggle-on-tap": if toggle_on_tap { "true" } else { "false" },
        "aria-describedby": (ctx.open)().then(|| ctx.tooltip_id.cloned()),
        onmouseenter: handle_mouse_enter,
        onmouseleave: handle_mouse_leave,
        onfocus: handle_focus,
        onblur: handle_blur,
        onkeydown: handle_keydown,
        onclick: handle_click,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    if let Some(dynamic) = props.r#as {
        dynamic.call(merged)
    } else {
        rsx! {
            div {
                ..merged,
                {props.children}
            }
        }
    }
}

/// The props for the [`Popup`] component
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Optional ID for the tooltip content
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Side of the trigger to place the tooltip
    #[props(default = ContentSide::Top)]
    pub side: ContentSide,

    /// Alignment of the tooltip relative to the trigger
    #[props(default = ContentAlign::Center)]
    pub align: ContentAlign,

    /// Additional attributes for the tooltip content element
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the tooltip content
    pub children: Element,
}

/// # Popup
///
/// The content component for the [`Root`] that displays the actual tooltip message. The content will only be
/// rendered when the tooltip is open (as controlled by the [`Trigger`] component).
///
/// This must be used inside a [`Root`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::{Tooltip, ContentSide};
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Tooltip::Root {
///             Tooltip::Trigger {
///                 "Rich content"
///             }
///             Tooltip::Popup {
///                 side: ContentSide::Left,
///                 style: "width: 200px;",
///                 h4 { style: "margin-top: 0; margin-bottom: 8px;", "Root title" }
///                 p { style: "margin: 0;", "This tooltip contains rich HTML content with styling." }
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Popup`] component defines the following data attributes you can use to control styling:
/// - `data-state`: Indicates the current state of the tooltip. Values are `open` or `closed`.
/// - `data-side`: Indicates which side of the trigger the tooltip is positioned. Values are `top`, `right`, `bottom`, or `left`.
/// - `data-align`: Indicates the alignment of the tooltip. Values are `start`, `center`, or `end`.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let mut ctx: TooltipCtx = use_context();

    let unique_id = use_unique_id();
    let id = use_id_or(unique_id, props.id);

    use_effect(move || {
        ctx.tooltip_id.set(id());
    });

    // Only render if the tooltip is open
    let animated = use_animated_open(ctx.open);

    // Create the tooltip content
    rsx! {
        if animated.render() {
            div {
                id,
                role: "tooltip",
                "data-state": if ctx.open.cloned() { "open" } else { "closed" },
                "data-side": props.side.as_str(),
                "data-align": props.align.as_str(),
                onmouseenter: move |_| {
                    if !(ctx.disabled)() {
                        ctx.set_open.call(true);
                    }
                },
                onmouseleave: move |_| {
                    if !(ctx.disabled)() {
                        ctx.set_open.call(false);
                    }
                },
                onmounted: move |evt| animated.onmounted(evt.data()),
                ..props.attributes,
                {props.children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_trigger_supports_toggle_on_tap_via_ssr() {
        #[component]
        fn Demo() -> Element {
            rsx! {
                Root { default_open: true,
                    Trigger { toggle_on_tap: true, "Info" }
                    Popup { "Helpful tip" }
                }
            }
        }

        let mut dom = VirtualDom::new(Demo);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-toggle-on-tap="true""#));
        assert!(html.contains("Helpful tip"));
    }
}
