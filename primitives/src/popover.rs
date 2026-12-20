//! Defines the Base UI-style popover primitives (`Root`, `Trigger`, `Popup`,
//! `Title`, `Description`, `Close`) alongside backward-compatible `Popover*` components.

use dioxus_core::prelude::*;

use crate::{
    data_flag, use_animated_open, use_controlled, use_focus_trap, use_global_escape_listener,
    use_id_or, use_outside_dismiss, use_unique_id, ContentAlign, ContentSide,
};

#[derive(Clone, Copy)]
struct PopoverCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    is_modal: ReadSignal<bool>,
    labelledby: Signal<String>,
    title_id: Signal<String>,
    describedby: Signal<String>,
    root_id: Memo<String>,
}

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Whether the popover is a modal and should capture focus.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub is_modal: ReadSignal<bool>,

    /// The controlled open state of the popover.
    pub open: ReadSignal<Option<bool>>,

    /// The default open state when uncontrolled.
    #[props(default)]
    pub default_open: bool,

    /// Callback fired when the open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,

    /// The id of the popover root element.
    pub id: ReadSignal<Option<String>>,

    /// Additional attributes to apply to the popover root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the popover root component.
    pub children: Element,
}

/// # Root
///
/// The `Root` component wraps all the popover components and manages the state. You can define a
/// [`Trigger`] component to toggle the popover's open state, and a [`Popup`] (or [`Popup`])
/// component to define the content that appears when the popover is open.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Popover;
///
/// #[component]
/// fn Demo() -> Element {
///     let mut open = use_signal(|| false);
///
///     rsx! {
///         Popover::Root {
///             open: open(),
///             on_open_change: move |v| open.set(v),
///             Popover::Trigger {
///                 "Show Popover"
///             }
///             Popover::Popup {
///                 gap: "0.25rem",
///                 h3 {
///                     padding_top: "0.25rem",
///                     padding_bottom: "0.25rem",
///                     width: "100%",
///                     text_align: "center",
///                     margin: 0,
///                     "Delete Item?"
///                 }
///                 button {
///                     onclick: move |_| {
///                         open.set(false);
///                     },
///                     "Yes!"
///                 }
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Root`] component defines the following data attributes:
/// - `data-state`: `open` or `closed`.
/// - `data-open` / `data-closed`: Base UI boolean state attributes.
#[component]
pub fn Root(props: RootProps) -> Element {
    let labelledby = use_unique_id();
    let title_id = use_unique_id();
    let describedby = use_unique_id();
    let gen_root_id = use_unique_id();
    let root_id = use_id_or(gen_root_id, props.id);

    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);

    use_context_provider(|| PopoverCtx {
        open,
        set_open,
        is_modal: props.is_modal,
        labelledby,
        title_id,
        describedby,
        root_id,
    });

    let is_open = open();

    rsx! {
        div {
            id: root_id,
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            ..props.attributes,
            {props.children}
        }
    }
}

/// The props for the [`Popup`] component.
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// The id of the popover content element.
    pub id: ReadSignal<Option<String>>,

    /// CSS class for the popover content.
    #[props(default)]
    pub class: Option<String>,

    /// Side of the trigger to place the popover.
    #[props(default = ContentSide::Bottom)]
    pub side: ContentSide,

    /// Alignment of the popover relative to the trigger.
    #[props(default = ContentAlign::Center)]
    pub align: ContentAlign,

    /// Whether pressing Escape closes the popover. Defaults to `true`.
    #[props(default = true)]
    pub close_on_escape: bool,

    /// Whether clicking outside the popover closes it. Defaults to `true`.
    #[props(default = true)]
    pub close_on_outside_click: bool,

    /// Additional attributes to apply to the content element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the popover content component.
    pub children: Element,
}

/// # Popup
///
/// The `Popup` component defines the content of the popover. This component will
/// only be rendered if the popover is open, and it will handle focus trapping if the popover is modal.
///
/// This must be used inside a [`Root`] (or [`Root`]) component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Popover;
///
/// #[component]
/// fn Demo() -> Element {
///     let mut open = use_signal(|| false);
///
///     rsx! {
///         Popover::Root {
///             open: open(),
///             on_open_change: move |v| open.set(v),
///             Popover::Trigger {
///                 "Show Popover"
///             }
///             Popover::Popup {
///                 gap: "0.25rem",
///                 h3 {
///                     padding_top: "0.25rem",
///                     padding_bottom: "0.25rem",
///                     width: "100%",
///                     text_align: "center",
///                     margin: 0,
///                     "Delete Item?"
///                 }
///                 button {
///                     onclick: move |_| {
///                         open.set(false);
///                     },
///                     "Yes!"
///                 }
///             }
///         }
///     }
/// }
/// ```
///
/// ## Styling
///
/// The [`Popup`] component defines the following data attributes:
/// - `data-state`: `open` or `closed`.
/// - `data-open` / `data-closed`: Base UI boolean state attributes.
/// - `data-side`: `top`, `right`, `bottom`, or `left`.
/// - `data-align`: `start`, `center`, or `end`.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx: PopoverCtx = use_context();
    let open = ctx.open;
    let is_modal = ctx.is_modal;

    let gen_id = use_unique_id();
    let id = use_id_or(gen_id, props.id);

    let animated = use_animated_open(ctx.open);
    let trap_active = use_memo(move || animated.render() && open() && is_modal());
    use_focus_trap(id, trap_active);

    rsx! {
        if animated.render() {
            PopupRendered {
                id,
                class: props.class,
                side: props.side,
                align: props.align,
                close_on_escape: props.close_on_escape,
                close_on_outside_click: props.close_on_outside_click,
                onmounted: move |evt: MountedEvent| animated.onmounted(evt.data()),
                attributes: props.attributes,
                children: props.children
            }
        }
    }
}

/// The rendered content of the popover. This is separated out so the global event listener
/// is only added when the popover is actually rendered.
#[component]
fn PopupRendered(
    id: String,
    class: Option<String>,
    side: ContentSide,
    align: ContentAlign,
    #[props(default = true)] close_on_escape: bool,
    #[props(default = true)] close_on_outside_click: bool,
    #[props(default)] onmounted: EventHandler<MountedEvent>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx: PopoverCtx = use_context();
    let open = ctx.open;
    let is_open = open();
    let set_open = ctx.set_open;

    use_global_escape_listener(move || {
        if close_on_escape {
            set_open.call(false);
        }
    });
    use_outside_dismiss(ctx.root_id, move || {
        if close_on_outside_click {
            set_open.call(false);
        }
    });

    rsx! {
        if crate::dom::needs_rsx_outside_dismiss_backdrop() && is_open {
            div {
                role: "presentation",
                aria_hidden: "true",
                "data-dx-dismiss-backdrop": "true",
                style: "position: fixed; inset: 0; background: transparent; z-index: 1490;",
                onclick: move |_| set_open.call(false),
            }
        }
        div {
            id,
            role: "dialog",
            aria_modal: (ctx.is_modal)().then_some("true"),
            aria_labelledby: ctx.title_id,
            aria_describedby: ctx.describedby,
            aria_hidden: (!is_open).then_some("true"),
            class: class.unwrap_or_else(|| "dx-popover-content".to_string()),
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            "data-side": side.as_str(),
            "data-align": align.as_str(),
            onmounted: move |evt| onmounted.call(evt),
            ..attributes,
            {children}
        }
    }
}

/// The props for the [`Trigger`] component.
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional attributes to apply to the trigger element.
    #[props(extends = GlobalAttributes)]
    #[props(extends = button)]
    pub attributes: Vec<Attribute>,

    /// The children of the trigger component.
    pub children: Element,
}

/// # Trigger
///
/// The `Trigger` is a button that toggles the visibility of the [`Popup`].
///
/// This must be used inside a [`Root`] (or [`Root`]) component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Popover;
///
/// #[component]
/// fn Demo() -> Element {
///     let mut open = use_signal(|| false);
///
///     rsx! {
///         Popover::Root {
///             open: open(),
///             on_open_change: move |v| open.set(v),
///             Popover::Trigger {
///                 "Show Popover"
///             }
///             Popover::Popup {
///                 gap: "0.25rem",
///                 h3 {
///                     padding_top: "0.25rem",
///                     padding_bottom: "0.25rem",
///                     width: "100%",
///                     text_align: "center",
///                     margin: 0,
///                     "Delete Item?"
///                 }
///                 button {
///                     onclick: move |_| {
///                         open.set(false);
///                     },
///                     "Yes!"
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx: PopoverCtx = use_context();
    let mut id = ctx.labelledby;
    let id_attribute = props
        .attributes
        .iter()
        .find(|attr| attr.name == "id")
        .cloned();
    use_effect(use_reactive!(|id_attribute| {
        if let Some(id_attribute) = id_attribute {
            match &id_attribute.value {
                dioxus_vdom::AttributeValue::Text(val) => id.set(val.to_string()),
                dioxus_vdom::AttributeValue::Float(val) => id.set(val.to_string()),
                dioxus_vdom::AttributeValue::Int(val) => id.set(val.to_string()),
                dioxus_vdom::AttributeValue::Bool(val) => id.set(val.to_string()),
                _ => {}
            }
        }
    }));

    let is_open = (ctx.open)();

    rsx! {
        button {
            id,
            r#type: "button",
            aria_haspopup: "dialog",
            aria_expanded: is_open,
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            "data-popup-open": data_flag(is_open),
            onclick: move |e| {
                e.stop_propagation();
                ctx.set_open.call(!(ctx.open)());
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Optional ID for the popover title.
    pub id: ReadSignal<Option<String>>,
    /// Additional attributes for the title element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Title contents.
    pub children: Element,
}

/// Accessible heading that labels the popover popup.
#[component]
pub fn Title(props: TitleProps) -> Element {
    let ctx: PopoverCtx = use_context();
    let id = use_id_or(ctx.title_id, props.id);

    rsx! {
        h2 {
            id,
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Optional ID for the popover description.
    pub id: ReadSignal<Option<String>>,
    /// Additional attributes for the description element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Description contents.
    pub children: Element,
}

/// Accessible description linked to the popover popup.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let ctx: PopoverCtx = use_context();
    let id = use_id_or(ctx.describedby, props.id);

    rsx! {
        p {
            id,
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Close`].
#[derive(Props, Clone, PartialEq)]
pub struct CloseProps {
    /// Whether the close button is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Optional click handler run alongside closing the popover.
    #[props(default)]
    pub onclick: Callback<MouseEvent>,
    /// Additional attributes for the close button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Close button contents.
    pub children: Element,
}

/// Button that closes the popover.
#[component]
pub fn Close(props: CloseProps) -> Element {
    let ctx: PopoverCtx = use_context();

    rsx! {
        button {
            r#type: "button",
            disabled: props.disabled,
            "data-disabled": data_flag((props.disabled)()),
            onclick: move |evt| {
                if !(props.disabled)() {
                    ctx.set_open.call(false);
                    props.onclick.call(evt);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
