use dioxus::prelude::*;
use dioxus_icons::lucide::{Maximize2, Minimize2};
use dioxus_primitives::Drawer as DrawerPrimitive;
pub use dioxus_primitives::Drawer::DrawerSide;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/drawer/style.css")]
pub struct Styles;

/// Size preset for [`Drawer()`] (width on left/right, max-height on top/bottom).
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerSize {
    /// Compact drawer (`18rem` / `40dvh`).
    Sm,
    /// Standard drawer (`24rem` / `65dvh`, default).
    #[default]
    Md,
    /// Wide drawer (`34rem` / `85dvh`).
    Lg,
    /// Extra-wide drawer (`48rem` / `92dvh`).
    Xl,
    /// Full-screen drawer.
    Full,
}

impl DrawerSize {
    fn as_str(self) -> &'static str {
        match self {
            DrawerSize::Sm => "sm",
            DrawerSize::Md => "md",
            DrawerSize::Lg => "lg",
            DrawerSize::Xl => "xl",
            DrawerSize::Full => "full",
        }
    }
}

/// Visual attachment style for [`Drawer()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerVariant {
    /// Edge-attached sheet (default).
    #[default]
    Default,
    /// Floating inset card drawer with rounded corners on all sides.
    Floating,
}

impl DrawerVariant {
    fn as_str(self) -> &'static str {
        match self {
            DrawerVariant::Default => "default",
            DrawerVariant::Floating => "floating",
        }
    }
}

/// Footer alignment preset for [`DrawerFooter()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerFooterAlign {
    /// Right-aligned actions (default).
    #[default]
    End,
    /// Left-aligned actions.
    Start,
    /// Space-between layout (e.g. reset on left, apply on right).
    Between,
    /// Equal-width stretched buttons across the full footer width.
    Stretch,
}

impl DrawerFooterAlign {
    fn as_str(self) -> &'static str {
        match self {
            DrawerFooterAlign::End => "end",
            DrawerFooterAlign::Start => "start",
            DrawerFooterAlign::Between => "between",
            DrawerFooterAlign::Stretch => "stretch",
        }
    }
}

#[derive(Clone)]
struct DrawerChromeContext {
    maximizable: bool,
    maximized: Signal<bool>,
    on_maximized_change: Option<Callback<bool>>,
    maximize_label: String,
    loading: bool,
    loading_text: Option<String>,
    progress: Option<f64>,
}

/// Props for the styled [`Drawer()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct DrawerProps {
    /// Optional DOM id.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Controlled open state.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,

    /// Initial open state when uncontrolled.
    #[props(default)]
    pub default_open: bool,

    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,

    /// Edge from which the drawer slides in (`Bottom`, `Top`, `Left`, `Right`).
    #[props(default)]
    pub side: DrawerSide,

    /// Whether the drawer behaves as a modal dialog (default `true`). Set `false` for non-modal docked panels.
    #[props(default = true)]
    pub modal: bool,

    /// Size preset (`Sm`, `Md`, `Lg`, `Xl`, `Full`).
    #[props(default)]
    pub size: DrawerSize,

    /// Visual style (`Default` edge-attached or `Floating` detached inset).
    #[props(default)]
    pub variant: DrawerVariant,

    /// Apply frosted backdrop blur behind the drawer.
    #[props(default)]
    pub blur_backdrop: bool,

    /// Render a built-in expand/restore fullscreen toggle button inside [`DrawerContent()`].
    #[props(default)]
    pub maximizable: bool,

    /// Initial maximized state when `maximizable` is `true`.
    #[props(default)]
    pub default_maximized: bool,

    /// Callback fired whenever the maximized state toggles.
    #[props(default)]
    pub on_maximized_change: Option<Callback<bool>>,

    /// Accessible label for the maximize/restore button (defaults to `"Toggle full screen"`).
    #[props(default)]
    pub maximize_label: Option<String>,

    /// Show a frosted loading spinner overlay over [`DrawerContent()`].
    #[props(default)]
    pub loading: bool,

    /// Optional status text displayed beneath the loading spinner.
    #[props(default)]
    pub loading_text: Option<String>,

    /// Optional top progress bar percentage (`0.0..=100.0`). Pass `Some(f64::NAN)` for indeterminate shimmer.
    #[props(default)]
    pub progress: Option<f64>,

    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Drawer children.
    pub children: Element,
}

#[component]
pub fn Drawer(props: DrawerProps) -> Element {
    let maximized = use_signal(|| props.default_maximized);
    use_context_provider(|| DrawerChromeContext {
        maximizable: props.maximizable,
        maximized,
        on_maximized_change: props.on_maximized_change,
        maximize_label: props
            .maximize_label
            .clone()
            .unwrap_or_else(|| "Toggle full screen".to_string()),
        loading: props.loading,
        loading_text: props.loading_text.clone(),
        progress: props.progress,
    });

    let effective_size = if maximized() {
        DrawerSize::Full
    } else {
        props.size
    };

    let base = attributes!(div {
        class: Styles::dx_drawer,
        "data-size": effective_size.as_str(),
        "data-variant": props.variant.as_str(),
        "data-blur": if props.blur_backdrop { "true" } else { "false" },
        "data-modal": if props.modal { "true" } else { "false" },
        "data-maximized": if maximized() { "true" } else { "false" },
        "data-loading": if props.loading { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        DrawerPrimitive::Root {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            side: props.side,
            modal: props.modal,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn DrawerTrigger(props: DrawerPrimitive::TriggerProps) -> Element {
    rsx! {
        DrawerPrimitive::Trigger {
            class: Styles::dx_drawer_trigger,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn DrawerBackdrop(props: DrawerPrimitive::BackdropProps) -> Element {
    let chrome = try_use_context::<DrawerChromeContext>();
    let is_loading = chrome.as_ref().is_some_and(|c| c.loading);
    rsx! {
        DrawerPrimitive::Backdrop {
            class: Styles::dx_drawer_backdrop,
            close_on_click: props.close_on_click && !is_loading,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn DrawerContent(props: DrawerPrimitive::PopupProps) -> Element {
    let chrome = try_use_context::<DrawerChromeContext>();

    rsx! {
        DrawerPrimitive::Popup {
            class: Styles::dx_drawer_content,
            attributes: props.attributes,
            if let Some(ref c) = chrome {
                if let Some(pct) = c.progress {
                    div {
                        class: Styles::dx_drawer_progress,
                        role: "progressbar",
                        aria_valuemin: "0",
                        aria_valuemax: "100",
                        aria_valuenow: if pct.is_finite() { Some(format!("{:.0}", pct.clamp(0.0, 100.0))) } else { None },
                        if pct.is_finite() {
                            div {
                                class: Styles::dx_drawer_progress_fill,
                                style: format!("width: {:.1}%;", pct.clamp(0.0, 100.0)),
                            }
                        } else {
                            div { class: Styles::dx_drawer_progress_indeterminate }
                        }
                    }
                }
                if c.maximizable {
                    {
                        let mut max_sig = c.maximized;
                        let on_max = c.on_maximized_change;
                        let label = c.maximize_label.clone();
                        let is_max = (c.maximized)();
                        rsx! {
                            button {
                                r#type: "button",
                                class: Styles::dx_drawer_maximize,
                                aria_label: "{label}",
                                aria_pressed: if is_max { "true" } else { "false" },
                                onclick: move |_| {
                                    let next = !max_sig();
                                    max_sig.set(next);
                                    if let Some(cb) = &on_max {
                                        cb.call(next);
                                    }
                                },
                                if is_max {
                                    Minimize2 { size: "0.95rem" }
                                } else {
                                    Maximize2 { size: "0.95rem" }
                                }
                            }
                        }
                    }
                }
            }
            {props.children}
            if let Some(ref c) = chrome {
                if c.loading {
                    div {
                        class: Styles::dx_drawer_loading_overlay,
                        role: "status",
                        aria_live: "polite",
                        aria_busy: "true",
                        span { class: Styles::dx_drawer_spinner, aria_hidden: "true" }
                        if let Some(ref text) = c.loading_text {
                            span { class: Styles::dx_drawer_loading_text, "{text}" }
                        }
                    }
                }
            }
        }
    }
}

/// Sticky header container inside [`DrawerContent()`].
#[component]
pub fn DrawerHeader(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_drawer_header,
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

/// Scrollable body container inside [`DrawerContent()`] with contained touch scroll.
#[component]
pub fn DrawerBody(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_drawer_body,
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

/// Sticky footer container inside [`DrawerContent()`] with alignment and mobile safe-area inset support.
#[component]
pub fn DrawerFooter(
    #[props(default)] align: DrawerFooterAlign,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_drawer_footer,
        "data-align": align.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

#[component]
pub fn DrawerHandle(props: DrawerPrimitive::HandleProps) -> Element {
    rsx! {
        DrawerPrimitive::Handle {
            class: Styles::dx_drawer_handle,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn DrawerTitle(props: DrawerPrimitive::TitleProps) -> Element {
    rsx! {
        DrawerPrimitive::Title {
            class: Styles::dx_drawer_title,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn DrawerDescription(props: DrawerPrimitive::DescriptionProps) -> Element {
    rsx! {
        DrawerPrimitive::Description {
            class: Styles::dx_drawer_description,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn DrawerClose(props: DrawerPrimitive::CloseProps) -> Element {
    rsx! {
        DrawerPrimitive::Close {
            class: Styles::dx_drawer_close,
            attributes: props.attributes,
            {props.children}
        }
    }
}
