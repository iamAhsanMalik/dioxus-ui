//! Defines the compound `Dialog` primitives: `Root`, `Trigger`, `Backdrop`,
//! `Popup`, `Title`, `Description`, and `Close`.

use dioxus_core::prelude::*;

use crate::{
    data_flag, use_animated_open, use_controlled, use_focus_trap, use_global_escape_listener,
    use_id_or, use_outside_dismiss, use_unique_id,
};

/// Context for the `Dialog` primitive hierarchy.
#[derive(Clone, Copy)]
pub struct DialogCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    is_modal: ReadSignal<bool>,
    dialog_labelledby: Signal<String>,
    dialog_describedby: Signal<String>,
}

impl DialogCtx {
    /// Returns whether the dialog is open.
    pub fn is_open(&self) -> bool {
        self.open.cloned()
    }

    /// Sets the open state of the dialog.
    pub fn set_open(&self, open: bool) {
        self.set_open.call(open);
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Whether the dialog is modal and traps keyboard focus when open.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub modal: ReadSignal<bool>,

    /// The controlled `open` state of the dialog.
    pub open: ReadSignal<Option<bool>>,

    /// The default `open` state when uncontrolled.
    #[props(default)]
    pub default_open: bool,

    /// Callback fired when the open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,

    /// Dialog parts (`Trigger`, `Backdrop`, `Popup`, etc.).
    pub children: Element,
}

/// Dialog root provider.
///
/// Manages controlled/uncontrolled open state and provides context to `Trigger`,
/// `Backdrop`, `Popup`, `Title`, `Description`, and `Close`.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Dialog;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Dialog::Root {
///             Dialog::Trigger { "Open" }
///             Dialog::Backdrop {}
///             Dialog::Popup {
///                 Dialog::Title { "Confirm" }
///                 Dialog::Description { "Are you sure?" }
///                 Dialog::Close { "Cancel" }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let dialog_labelledby = use_unique_id();
    let dialog_describedby = use_unique_id();
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);

    use_context_provider(|| DialogCtx {
        open,
        set_open,
        is_modal: props.modal,
        dialog_labelledby,
        dialog_describedby,
    });

    props.children
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Whether the trigger button is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Optional click handler run alongside opening the dialog.
    #[props(default)]
    pub onclick: Callback<MouseEvent>,

    /// Additional attributes applied to the trigger button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Trigger button contents.
    pub children: Element,
}

/// Button that opens the dialog.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx: DialogCtx = use_context();
    let is_open = (ctx.open)();

    rsx! {
        button {
            r#type: "button",
            disabled: props.disabled,
            aria_haspopup: "dialog",
            aria_expanded: is_open,
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            "data-popup-open": data_flag(is_open),
            "data-disabled": data_flag((props.disabled)()),
            onclick: move |evt| {
                if !(props.disabled)() {
                    ctx.set_open(true);
                    props.onclick.call(evt);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Backdrop`].
#[derive(Props, Clone, PartialEq)]
pub struct BackdropProps {
    /// Optional ID for the backdrop element.
    pub id: ReadSignal<Option<String>>,

    /// Whether clicking the backdrop closes the dialog. Defaults to `true`.
    #[props(default = true)]
    pub close_on_click: bool,

    /// Additional attributes applied to the backdrop element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional children inside the backdrop.
    #[props(default)]
    pub children: Element,
}

/// Visual backdrop rendered behind [`Popup`] while the dialog is open or exiting.
#[component]
pub fn Backdrop(props: BackdropProps) -> Element {
    let ctx: DialogCtx = use_context();
    let is_open = (ctx.open)();
    let animated = use_animated_open(ctx.open);
    let unique_id = use_unique_id();
    let id = use_id_or(unique_id, props.id);

    rsx! {
        if animated.render() {
            div {
                id,
                role: "presentation",
                aria_hidden: (!is_open).then_some("true"),
                "data-state": if is_open { "open" } else { "closed" },
                "data-open": data_flag(is_open),
                "data-closed": data_flag(!is_open),
                onclick: move |_| {
                    if props.close_on_click && is_open {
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

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Optional ID for the dialog popup element.
    pub id: ReadSignal<Option<String>>,

    /// Optional CSS class for the dialog popup element.
    #[props(default)]
    pub class: Option<String>,

    /// Whether pressing Escape closes the dialog. Defaults to `true`.
    #[props(default = true)]
    pub close_on_escape: bool,

    /// Whether clicking outside the dialog closes it. Defaults to `true`.
    #[props(default = true)]
    pub close_on_outside_click: bool,

    /// Additional attributes applied to the dialog popup element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Dialog popup contents.
    pub children: Element,
}

/// Dialog popup panel. Only mounts while open or animating out.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx: DialogCtx = use_context();
    let animated = use_animated_open(ctx.open);

    rsx! {
        if animated.render() {
            PopupInner {
                id: props.id,
                class: props.class,
                close_on_escape: props.close_on_escape,
                close_on_outside_click: props.close_on_outside_click,
                onmounted: move |evt: MountedEvent| animated.onmounted(evt.data()),
                attributes: props.attributes,
                {props.children}
            }
        }
    }
}

#[component]
fn PopupInner(
    id: ReadSignal<Option<String>>,
    class: Option<String>,
    close_on_escape: bool,
    close_on_outside_click: bool,
    onmounted: EventHandler<MountedEvent>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx: DialogCtx = use_context();
    let open = ctx.open;
    let is_modal = ctx.is_modal;
    let set_open = ctx.set_open;

    use_global_escape_listener(move || {
        if close_on_escape {
            set_open.call(false);
        }
    });

    let gen_id = use_unique_id();
    let resolved_id = use_id_or(gen_id, id);

    use_outside_dismiss(resolved_id, move || {
        if close_on_outside_click {
            set_open.call(false);
        }
    });

    let trap_active = use_memo(move || open() && is_modal());
    use_focus_trap(resolved_id, trap_active);

    let is_open = open();

    rsx! {
        div {
            id: resolved_id,
            role: "dialog",
            aria_modal: if is_modal() { "true" } else { "false" },
            aria_labelledby: ctx.dialog_labelledby,
            aria_describedby: ctx.dialog_describedby,
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            class: class.unwrap_or_else(|| "dx-dialog".to_string()),
            onclick: move |evt| evt.stop_propagation(),
            onmounted,
            ..attributes,
            {children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// The ID of the dialog title element.
    pub id: ReadSignal<Option<String>>,
    /// Additional attributes for the dialog title element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the dialog title.
    pub children: Element,
}

/// Heading element that labels the dialog popup via `aria-labelledby`.
#[component]
pub fn Title(props: TitleProps) -> Element {
    let ctx: DialogCtx = use_context();
    let id = use_id_or(ctx.dialog_labelledby, props.id);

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
    /// The ID of the dialog description element.
    pub id: ReadSignal<Option<String>>,
    /// Additional attributes for the dialog description element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the dialog description.
    pub children: Element,
}

/// Description element linked to the dialog popup via `aria-describedby`.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let ctx: DialogCtx = use_context();
    let id = use_id_or(ctx.dialog_describedby, props.id);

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

    /// Optional click handler run alongside closing the dialog.
    #[props(default)]
    pub onclick: Callback<MouseEvent>,

    /// Additional attributes applied to the close button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Close button contents.
    pub children: Element,
}

/// Button that closes the dialog.
#[component]
pub fn Close(props: CloseProps) -> Element {
    let ctx: DialogCtx = use_context();

    rsx! {
        button {
            r#type: "button",
            disabled: props.disabled,
            "data-disabled": data_flag((props.disabled)()),
            onclick: move |evt| {
                if !(props.disabled)() {
                    ctx.set_open(false);
                    props.onclick.call(evt);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
