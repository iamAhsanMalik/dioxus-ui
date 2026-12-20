//! Headless slide-over drawer primitive (`Drawer::Root`, `Trigger`, `Backdrop`, `Popup`,
//! `Handle`, `Title`, `Description`, `Close`).

use crate::{
    data_flag, use_animated_open, use_controlled, use_focus_trap, use_global_escape_listener,
    use_id_or, use_unique_id, AnimatedOpen,
};
use dioxus_core::prelude::*;

/// Screen edge from which the drawer slides in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerSide {
    /// Slides up from the bottom edge (mobile sheet style).
    #[default]
    Bottom,
    /// Slides in from the right edge.
    Right,
    /// Slides in from the left edge.
    Left,
    /// Slides down from the top edge.
    Top,
}

impl DrawerSide {
    /// Returns the `data-side` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Right => "right",
            Self::Left => "left",
            Self::Top => "top",
        }
    }
}

#[derive(Clone, Copy)]
struct DrawerContext {
    open: Memo<bool>,
    set_open: Callback<bool>,
    animated_open: AnimatedOpen,
    side: ReadSignal<DrawerSide>,
    modal: ReadSignal<bool>,
    popup_id: Memo<String>,
    title_id: Signal<String>,
    description_id: Signal<String>,
    has_title: Signal<bool>,
    has_description: Signal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Optional explicit DOM id for the drawer popup.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Controlled open state.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,

    /// Initial open state when uncontrolled.
    #[props(default)]
    pub default_open: bool,

    /// Callback invoked when the drawer requests an open state change.
    #[props(default)]
    pub on_open_change: Callback<bool>,

    /// Edge of the viewport from which the drawer enters.
    #[props(default)]
    pub side: ReadSignal<DrawerSide>,

    /// Whether the drawer traps focus and behaves as a modal dialog.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub modal: ReadSignal<bool>,

    /// Whether pressing Escape closes the drawer. Defaults to `true`.
    #[props(default = true)]
    pub close_on_escape: bool,

    /// Additional HTML attributes applied to the root wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Child elements such as [`Trigger`], [`Backdrop`], and [`Popup`].
    pub children: Element,
}

/// Root provider for a slide-over drawer.
///
/// # Example
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Drawer;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Drawer::Root {
///             Drawer::Trigger { "Open drawer" }
///             Drawer::Backdrop {}
///             Drawer::Popup {
///                 Drawer::Handle {}
///                 Drawer::Title { "Filters" }
///                 Drawer::Description { "Refine your search results." }
///                 Drawer::Close { "Done" }
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let animated_open = use_animated_open(open);
    let gen_id = use_unique_id();
    let popup_id = use_id_or(gen_id, props.id);
    let title_id = use_unique_id();
    let description_id = use_unique_id();
    let has_title = use_signal(|| false);
    let has_description = use_signal(|| false);

    let trap_active = use_memo(move || open() && (props.modal)());
    use_focus_trap(popup_id, trap_active);

    use_context_provider(|| DrawerContext {
        open,
        set_open,
        animated_open,
        side: props.side,
        modal: props.modal,
        popup_id,
        title_id,
        description_id,
        has_title,
        has_description,
    });

    let is_open = open();

    rsx! {
        if is_open && props.close_on_escape {
            DrawerEscapeGuard { on_escape: move |_| set_open.call(false) }
        }
        div {
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            "data-side": (props.side)().as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

#[component]
fn DrawerEscapeGuard(on_escape: Callback<()>) -> Element {
    use_global_escape_listener(move || on_escape.call(()));
    rsx! {}
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes applied to the trigger button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Trigger content.
    pub children: Element,
}

/// Button that opens (or toggles) the parent [`Root`] drawer.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx: DrawerContext = use_context();
    let is_open = (ctx.open)();

    rsx! {
        button {
            r#type: "button",
            aria_haspopup: "dialog",
            aria_expanded: is_open,
            aria_controls: "{ctx.popup_id}",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            onclick: move |_| ctx.set_open.call(!is_open),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Backdrop`].
#[derive(Props, Clone, PartialEq)]
pub struct BackdropProps {
    /// Whether clicking the backdrop dismisses the drawer. Defaults to `true`.
    #[props(default = true)]
    pub close_on_click: bool,

    /// Additional HTML attributes applied to the backdrop element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Dimmed backdrop rendered behind [`Popup`] while open.
#[component]
pub fn Backdrop(props: BackdropProps) -> Element {
    let ctx: DrawerContext = use_context();
    if !ctx.animated_open.render() {
        return rsx! {};
    }
    let is_open = (ctx.open)();

    rsx! {
        div {
            aria_hidden: "true",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            onclick: move |_| {
                if props.close_on_click {
                    ctx.set_open.call(false);
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Additional HTML attributes applied to the dialog surface.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Drawer panel contents.
    pub children: Element,
}

/// Slide-over dialog surface (`role="dialog"`, `aria-modal`).
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx: DrawerContext = use_context();
    if !ctx.animated_open.render() {
        return rsx! {};
    }
    let is_open = (ctx.open)();
    let side = (ctx.side)();
    let modal = (ctx.modal)();
    let labelledby = if (ctx.has_title)() {
        Some((ctx.title_id)())
    } else {
        None
    };
    let describedby = if (ctx.has_description)() {
        Some((ctx.description_id)())
    } else {
        None
    };

    rsx! {
        div {
            id: "{ctx.popup_id}",
            role: "dialog",
            aria_modal: if modal { "true" } else { "false" },
            aria_labelledby: labelledby,
            aria_describedby: describedby,
            tabindex: "-1",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            "data-side": side.as_str(),
            onmounted: move |evt| ctx.animated_open.onmounted(evt.data()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Handle`].
#[derive(Props, Clone, PartialEq)]
pub struct HandleProps {
    /// Additional HTML attributes applied to the grab handle indicator.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual grab bar indicator typically placed at the top of a bottom drawer.
#[component]
pub fn Handle(props: HandleProps) -> Element {
    rsx! {
        div {
            aria_hidden: "true",
            "data-drawer-handle": "",
            ..props.attributes,
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes applied to the heading element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Title text or markup.
    pub children: Element,
}

/// Accessible title associated with [`Popup`] via `aria-labelledby`.
#[component]
pub fn Title(props: TitleProps) -> Element {
    let mut ctx: DrawerContext = use_context();
    use_effect(move || {
        ctx.has_title.set(true);
    });
    use_drop(move || {
        ctx.has_title.set(false);
    });

    rsx! {
        h2 {
            id: "{ctx.title_id}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes applied to the description paragraph.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Description text or markup.
    pub children: Element,
}

/// Accessible description associated with [`Popup`] via `aria-describedby`.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let mut ctx: DrawerContext = use_context();
    use_effect(move || {
        ctx.has_description.set(true);
    });
    use_drop(move || {
        ctx.has_description.set(false);
    });

    rsx! {
        p {
            id: "{ctx.description_id}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Close`].
#[derive(Props, Clone, PartialEq)]
pub struct CloseProps {
    /// Additional HTML attributes applied to the close button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Button content.
    pub children: Element,
}

/// Button that closes the parent [`Root`] drawer.
#[component]
pub fn Close(props: CloseProps) -> Element {
    let ctx: DrawerContext = use_context();

    rsx! {
        button {
            r#type: "button",
            onclick: move |_| ctx.set_open.call(false),
            ..props.attributes,
            {props.children}
        }
    }
}
