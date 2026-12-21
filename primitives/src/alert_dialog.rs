//! Defines the [`Root`] component and its sub-components.

use crate::{
    data_flag, use_animated_open, use_focus_trap, use_global_escape_listener, use_id_or,
    use_unique_id,
};
use dioxus_core::prelude::*;

#[derive(Clone)]
struct AlertDialogCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    labelledby: String,
    describedby: String,
}

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// The id of the alert dialog root element. If not provided, a unique id will be generated.
    pub id: ReadSignal<Option<String>>,
    /// Whether the alert dialog should be open by default. This is only used if the `open` signal is not provided.
    #[props(default)]
    pub default_open: bool,
    /// The open state of the alert dialog. If this is provided, it will be used to control the open state of the dialog.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,
    /// Callback to handle changes in the open state of the dialog.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Additional attributes to extend the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the alert dialog root element.
    pub children: Element,
}

/// # Root
///
/// The entry point for the alert dialog. It manages the open state of the dialog and provides context to its children. You
/// can use it to create a backdrop for the dialog if needed. The contents will only be rendered when the dialog is open.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::AlertDialog;
///
/// #[component]
/// fn Demo() -> Element {
///     let mut open = use_signal(|| false);
///
///     rsx! {
///         button {
///             onclick: move |_| open.set(true),
///             "Show Alert Dialog"
///         }
///         AlertDialog::Root {
///             open: open(),
///             on_open_change: move |v| open.set(v),
///             AlertDialog::Popup {
///                 AlertDialog::Title { "Delete item" }
///                 AlertDialog::Description { "Are you sure you want to delete this item? This action cannot be undone." }
///                 AlertDialog::Actions {
///                     AlertDialog::Close { "Cancel" }
///                     AlertDialog::Action {
///                         on_click: move |_| tracing::info!("Item deleted"),
///                         "Delete"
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
/// - `data-state`: Indicates if the alert dialog is open or closed. It can be either "open" or "closed".
#[component]
pub fn Root(props: RootProps) -> Element {
    let labelledby = use_unique_id().to_string();
    let describedby = use_unique_id().to_string();
    let mut open_signal = use_signal(|| props.default_open);
    let set_open = use_callback(move |v: bool| {
        open_signal.set(v);
        props.on_open_change.call(v);
    });
    let open = use_memo(move || (props.open)().unwrap_or_else(&*open_signal));
    use_context_provider(|| AlertDialogCtx {
        open,
        set_open,
        labelledby,
        describedby,
    });

    let id = use_unique_id();
    let id = use_id_or(id, props.id);
    let animated = use_animated_open(open);

    let is_open = open();
    rsx! {
        if animated.render() {
            div {
                id,
                "data-state": if is_open { "open" } else { "closed" },
                "data-open": data_flag(is_open),
                "data-closed": data_flag(!is_open),
                onmounted: move |evt| animated.onmounted(evt.data()),
                ..props.attributes,
                {props.children}
            }
        }
    }
}

/// The props for the [`Popup`] component.
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// The id of the alert dialog content element. If not provided, a unique id will be generated.
    pub id: ReadSignal<Option<String>>,

    /// The class to apply to the alert dialog content element.
    #[props(default)]
    pub class: Option<String>,

    /// Whether pressing Escape closes the alert dialog. Defaults to `true`.
    #[props(default = true)]
    pub close_on_escape: bool,

    /// Additional attributes to extend the content element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the alert dialog content element.
    pub children: Element,
}

/// # Popup
///
/// The content of the alert dialog. Any interactive content in the dialog should be placed
/// inside this component. It will trap focus within the dialog while it is open
///
/// This must be used inside an [`Root`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::AlertDialog;
///
/// #[component]
/// fn Demo() -> Element {
///     let mut open = use_signal(|| false);
///
///     rsx! {
///         button {
///             onclick: move |_| open.set(true),
///             "Show Alert Dialog"
///         }
///         AlertDialog::Root {
///             open: open(),
///             on_open_change: move |v| open.set(v),
///             AlertDialog::Popup {
///                 AlertDialog::Title { "Delete item" }
///                 AlertDialog::Description { "Are you sure you want to delete this item? This action cannot be undone." }
///                 AlertDialog::Actions {
///                     AlertDialog::Close { "Cancel" }
///                     AlertDialog::Action {
///                         on_click: move |_| tracing::info!("Item deleted"),
///                         "Delete"
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx: AlertDialogCtx = use_context();

    let open = ctx.open;
    let set_open = ctx.set_open;
    let close_on_escape = props.close_on_escape;

    // Add a escape key listener to the document when the dialog is open. We can't
    // just add this to the dialog itself because it might not be focused if the user
    // is highlighting text or interacting with another element.
    use_global_escape_listener(move || {
        if close_on_escape {
            set_open.call(false);
        }
    });

    let gen_id = use_unique_id();
    let id = use_id_or(gen_id, props.id);
    use_focus_trap(id, open);

    let is_open = open();
    rsx! {
        div {
            id,
            role: "alertdialog",
            aria_modal: "true",
            aria_labelledby: ctx.labelledby.clone(),
            aria_describedby: ctx.describedby.clone(),
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            class: props.class.clone().unwrap_or_else(|| "dx-alert-dialog".to_string()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// The props for the [`Title`] component.
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional attributes to extend the title element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the title element.
    pub children: Element,
}

/// # Title
///
/// The title of the alert dialog. This will be used to label the dialog for accessibility purposes.
///
/// This must be used inside an [`Root`] component and should be placed inside an [`Popup`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::AlertDialog;
///
/// #[component]
/// fn Demo() -> Element {
///     let mut open = use_signal(|| false);
///
///     rsx! {
///         button {
///             onclick: move |_| open.set(true),
///             "Show Alert Dialog"
///         }
///         AlertDialog::Root {
///             open: open(),
///             on_open_change: move |v| open.set(v),
///             AlertDialog::Popup {
///                 AlertDialog::Title { "Delete item" }
///                 AlertDialog::Description { "Are you sure you want to delete this item? This action cannot be undone." }
///                 AlertDialog::Actions {
///                     AlertDialog::Close { "Cancel" }
///                     AlertDialog::Action {
///                         on_click: move |_| tracing::info!("Item deleted"),
///                         "Delete"
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Title(props: TitleProps) -> Element {
    let ctx: AlertDialogCtx = use_context();
    rsx! {
        h2 { id: ctx.labelledby.clone(), ..props.attributes, {props.children} }
    }
}

/// The props for the [`Description`] component.
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional attributes to extend the description element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the description element.
    pub children: Element,
}

/// # Description
///
/// The description of the alert dialog. This will be used to describe the dialog for accessibility purposes.
///
/// This must be used inside an [`Root`] component and should be placed inside an [`Popup`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::AlertDialog;
///
/// #[component]
/// fn Demo() -> Element {
///     let mut open = use_signal(|| false);
///
///     rsx! {
///         button {
///             onclick: move |_| open.set(true),
///             "Show Alert Dialog"
///         }
///         AlertDialog::Root {
///             open: open(),
///             on_open_change: move |v| open.set(v),
///             AlertDialog::Popup {
///                 AlertDialog::Title { "Delete item" }
///                 AlertDialog::Description { "Are you sure you want to delete this item? This action cannot be undone." }
///                 AlertDialog::Actions {
///                     AlertDialog::Close { "Cancel" }
///                     AlertDialog::Action {
///                         on_click: move |_| tracing::info!("Item deleted"),
///                         "Delete"
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let ctx: AlertDialogCtx = use_context();
    rsx! {
        p { id: ctx.describedby.clone(), ..props.attributes, {props.children} }
    }
}

/// The props for the [`Actions`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ActionsProps {
    /// Additional attributes to extend the actions element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the actions element.
    pub children: Element,
}

/// # Actions
///
/// The actions of the alert dialog. This will be used to group the actions.
///
/// This must be used inside an [`Root`] component and should be placed inside an [`Popup`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::AlertDialog;
///
/// #[component]
/// fn Demo() -> Element {
///     let mut open = use_signal(|| false);
///
///     rsx! {
///         button {
///             onclick: move |_| open.set(true),
///             "Show Alert Dialog"
///         }
///         AlertDialog::Root {
///             open: open(),
///             on_open_change: move |v| open.set(v),
///             AlertDialog::Popup {
///                 AlertDialog::Title { "Delete item" }
///                 AlertDialog::Description { "Are you sure you want to delete this item? This action cannot be undone." }
///                 AlertDialog::Actions {
///                     AlertDialog::Close { "Cancel" }
///                     AlertDialog::Action {
///                         on_click: move |_| tracing::info!("Item deleted"),
///                         "Delete"
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Actions(props: ActionsProps) -> Element {
    rsx! {
        div { ..props.attributes, {props.children} }
    }
}

/// The props for the [`Action()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ActionProps {
    /// When `true`, clicking the action does not automatically close the alert dialog.
    #[props(default)]
    pub prevent_auto_close: bool,
    /// The click event handler for the action button.
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    /// Additional attributes to extend the action button element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the action button.
    pub children: Element,
}

/// # Action
///
/// An action button for the alert dialog. In addition to running the `on_click` callback, it will also close the dialog when clicked.
///
/// This must be used inside an [`Root`] component and should be placed inside an [`Popup`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::AlertDialog;
///
/// #[component]
/// fn Demo() -> Element {
///     let mut open = use_signal(|| false);
///
///     rsx! {
///         button {
///             onclick: move |_| open.set(true),
///             "Show Alert Dialog"
///         }
///         AlertDialog::Root {
///             open: open(),
///             on_open_change: move |v| open.set(v),
///             AlertDialog::Popup {
///                 AlertDialog::Title { "Delete item" }
///                 AlertDialog::Description { "Are you sure you want to delete this item? This action cannot be undone." }
///                 AlertDialog::Actions {
///                     AlertDialog::Close { "Cancel" }
///                     AlertDialog::Action {
///                         on_click: move |_| tracing::info!("Item deleted"),
///                         "Delete"
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Action(props: ActionProps) -> Element {
    let ctx: AlertDialogCtx = use_context();
    let open = ctx.open;
    let set_open = ctx.set_open;
    let user_on_click = props.on_click;
    let prevent_auto_close = props.prevent_auto_close;
    let is_disabled = props.attributes.iter().any(|attr| {
        attr.name == "disabled"
            && match &attr.value {
                dioxus_vdom::AttributeValue::Bool(b) => *b,
                dioxus_vdom::AttributeValue::Text(s) => s != "false",
                _ => true,
            }
    });
    rsx! {
        button {
            tabindex: if open() { "0" } else { "-1" },
            type: "button",
            onclick: move |evt: MouseEvent| {
                if is_disabled {
                    return;
                }
                if !prevent_auto_close {
                    set_open.call(false);
                }
                if let Some(cb) = &user_on_click {
                    cb.call(evt.clone());
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// The props for the [`Close`] component.
#[derive(Props, Clone, PartialEq)]
pub struct CloseProps {
    /// The click event handler for the cancel button.
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    /// Additional attributes to extend the cancel button element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the cancel button.
    pub children: Element,
}

/// # Close
///
/// An cancel button for the alert dialog. In addition to running the `on_click` callback, it will also close the dialog when clicked.
///
/// This must be used inside an [`Root`] component and should be placed inside an [`Popup`] component.
///
/// ## Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::AlertDialog;
///
/// #[component]
/// fn Demo() -> Element {
///     let mut open = use_signal(|| false);
///
///     rsx! {
///         button {
///             onclick: move |_| open.set(true),
///             "Show Alert Dialog"
///         }
///         AlertDialog::Root {
///             open: open(),
///             on_open_change: move |v| open.set(v),
///             AlertDialog::Popup {
///                 AlertDialog::Title { "Delete item" }
///                 AlertDialog::Description { "Are you sure you want to delete this item? This action cannot be undone." }
///                 AlertDialog::Actions {
///                     AlertDialog::Close { "Cancel" }
///                     AlertDialog::Action {
///                         on_click: move |_| tracing::info!("Item deleted"),
///                         "Delete"
///                     }
///                 }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Close(props: CloseProps) -> Element {
    let ctx: AlertDialogCtx = use_context();
    let open = ctx.open;
    let set_open = ctx.set_open;
    let user_on_click = props.on_click;
    let on_click = use_callback(move |evt: MouseEvent| {
        set_open.call(false);
        if let Some(cb) = &user_on_click {
            cb.call(evt.clone());
        }
    });

    rsx! {
        button {
            tabindex: if open() { "0" } else { "-1" },
            type: "button",
            onclick: on_click,
            ..props.attributes,
            {props.children}
        }
    }
}
