//! Headless tail-following chat scroller primitive (`MessageScroller::Root`, `Viewport`,
//! `List`, `JumpToBottom`) with typed `web_sys` scroll tracking and zero `document::eval`.

use crate::{data_flag, use_unique_id};
use dioxus_core::prelude::*;

/// Pixel threshold from the bottom edge considered "pinned to tail".
pub const DEFAULT_FOLLOW_THRESHOLD_PX: f64 = 32.0;

/// Returns `true` when the viewport scroll position is within `threshold` pixels of the bottom.
pub fn is_at_bottom(
    scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
    threshold: f64,
) -> bool {
    let clamped_top = scroll_top.max(0.0);
    (scroll_height - (clamped_top + client_height)) <= threshold.max(0.0)
}

#[cfg(all(feature = "web", target_arch = "wasm32"))]
fn read_viewport_at_bottom(id: &str, threshold: f64) -> Option<bool> {
    let doc = web_sys::window()?.document()?;
    let el = doc.get_element_by_id(id)?;
    Some(is_at_bottom(
        el.scroll_top() as f64,
        el.client_height() as f64,
        el.scroll_height() as f64,
        threshold,
    ))
}

#[cfg(not(all(feature = "web", target_arch = "wasm32")))]
fn read_viewport_at_bottom(_id: &str, _threshold: f64) -> Option<bool> {
    None
}

#[cfg(all(feature = "web", target_arch = "wasm32"))]
fn scroll_viewport_to_bottom(id: &str) {
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(id))
    {
        el.set_scroll_top(el.scroll_height());
    }
}

#[cfg(not(all(feature = "web", target_arch = "wasm32")))]
fn scroll_viewport_to_bottom(_id: &str) {}

#[derive(Clone, Copy)]
struct MessageScrollerContext {
    viewport_id: Signal<String>,
    pinned: Signal<bool>,
    unread_count: ReadSignal<usize>,
    threshold: f64,
    on_pinned_change: Callback<bool>,
    on_jump_to_bottom: Callback<()>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Automatically follow new messages when pinned to the bottom. Defaults to `true`.
    #[props(default = true)]
    pub auto_follow: ReadSignal<bool>,

    /// Number of unseen messages below the current scroll position.
    #[props(default)]
    pub unread_count: ReadSignal<usize>,

    /// Reactive item count or version token; when it changes while `auto_follow` and pinned
    /// are active, the viewport smoothly pins to the bottom.
    #[props(default)]
    pub item_count: ReadSignal<usize>,

    /// Reactive streaming tick counter; when it changes while `auto_follow` and pinned
    /// are active (e.g. during token-by-token AI streaming), the viewport re-scrolls to the bottom.
    #[props(default)]
    pub stream_tick: ReadSignal<usize>,

    /// Distance in pixels from the bottom edge considered pinned.
    #[props(default = DEFAULT_FOLLOW_THRESHOLD_PX)]
    pub follow_threshold: f64,

    /// Callback invoked when the pinned-to-bottom state changes.
    #[props(default)]
    pub on_pinned_change: Callback<bool>,

    /// Callback invoked when the user activates [`JumpToBottom`].
    #[props(default)]
    pub on_jump_to_bottom: Callback<()>,

    /// Additional HTML attributes applied to the root wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Scroller subcomponents (`Viewport`, `List`, `JumpToBottom`).
    pub children: Element,
}

/// Root container for a tail-following chat message stream.
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::MessageScroller;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         MessageScroller::Root {
///             item_count: 2usize,
///             MessageScroller::Viewport {
///                 MessageScroller::List {
///                     div { "Hello!" }
///                     div { "How can I help?" }
///                 }
///             }
///             MessageScroller::JumpToBottom { "Jump to latest" }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let viewport_id = use_unique_id();
    let pinned = use_signal(|| true);

    use_effect(move || {
        let _count = (props.item_count)();
        let _tick = (props.stream_tick)();
        if (props.auto_follow)() && pinned() {
            let id = viewport_id();
            scroll_viewport_to_bottom(&id);
        }
    });

    use_context_provider(|| MessageScrollerContext {
        viewport_id,
        pinned,
        unread_count: props.unread_count,
        threshold: props.follow_threshold,
        on_pinned_change: props.on_pinned_change,
        on_jump_to_bottom: props.on_jump_to_bottom,
    });

    let is_pinned = pinned();
    let has_unread = (props.unread_count)() > 0;

    rsx! {
        div {
            "data-message-scroller": "",
            "data-pinned": data_flag(is_pinned),
            "data-has-unread": data_flag(has_unread),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Viewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ViewportProps {
    /// Accessible label for the message log viewport.
    #[props(default = "Conversation messages".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the scrollable viewport.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Typically contains [`List`].
    pub children: Element,
}

/// Scrollable chat viewport (`role="log"`, `aria-live="polite"`).
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    let mut ctx: MessageScrollerContext = use_context();
    let id = (ctx.viewport_id)();
    let id_for_scroll = id.clone();

    rsx! {
        div {
            id: "{id}",
            role: "log",
            aria_live: "polite",
            aria_label: "{props.aria_label}",
            tabindex: "0",
            "data-message-scroller-viewport": "",
            "data-pinned": data_flag((ctx.pinned)()),
            onscroll: move |_| {
                if let Some(at_bottom) = read_viewport_at_bottom(&id_for_scroll, ctx.threshold) {
                    if (ctx.pinned)() != at_bottom {
                        ctx.pinned.set(at_bottom);
                        ctx.on_pinned_change.call(at_bottom);
                    }
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Additional HTML attributes applied to the inner list container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Message items.
    pub children: Element,
}

/// Inner flex/stack container holding the conversation messages.
#[component]
pub fn List(props: ListProps) -> Element {
    rsx! {
        div {
            "data-message-scroller-list": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`JumpToBottom`].
#[derive(Props, Clone, PartialEq)]
pub struct JumpToBottomProps {
    /// Show the button even when already pinned to the bottom. Defaults to `false`.
    #[props(default)]
    pub always_visible: bool,

    /// Optional click handler run alongside scrolling to the bottom.
    #[props(default)]
    pub onclick: Callback<MouseEvent>,

    /// Additional HTML attributes applied to the button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Button label; defaults to `"Jump to latest"`.
    #[props(default)]
    pub children: Element,
}

/// Floating action button that scrolls the viewport back to the latest message.
#[component]
pub fn JumpToBottom(props: JumpToBottomProps) -> Element {
    let mut ctx: MessageScrollerContext = use_context();
    let is_pinned = (ctx.pinned)();
    let unread = (ctx.unread_count)();
    let visible = props.always_visible || !is_pinned || unread > 0;
    if !visible {
        return rsx! {};
    }

    let has_custom = props.children != VNode::empty();
    let label = if unread == 1 {
        "1 new message".to_string()
    } else if unread > 1 {
        format!("{unread} new messages")
    } else {
        "Jump to latest".to_string()
    };

    rsx! {
        button {
            r#type: "button",
            aria_label: "{label}",
            "data-message-scroller-jump": "",
            "data-unread": "{unread}",
            onclick: move |evt| {
                let id = (ctx.viewport_id)();
                scroll_viewport_to_bottom(&id);
                ctx.pinned.set(true);
                ctx.on_pinned_change.call(true);
                ctx.on_jump_to_bottom.call(());
                props.onclick.call(evt);
            },
            ..props.attributes,
            if has_custom {
                {props.children}
            } else {
                "{label}"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_at_bottom;

    #[test]
    fn bottom_threshold_detection_works() {
        assert!(is_at_bottom(700.0, 300.0, 1000.0, 32.0));
        assert!(is_at_bottom(680.0, 300.0, 1000.0, 32.0));
        assert!(!is_at_bottom(600.0, 300.0, 1000.0, 32.0));
        // iOS negative overscroll bounce is clamped to 0.0
        assert!(is_at_bottom(-50.0, 300.0, 300.0, 32.0));
        assert!(!is_at_bottom(-50.0, 300.0, 600.0, 32.0));
    }
}
