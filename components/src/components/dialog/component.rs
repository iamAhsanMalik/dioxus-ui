use dioxus::prelude::*;
use dioxus_icons::lucide::{Maximize2, Minimize2, X};
use dioxus_primitives::Dialog;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/dialog/style.css")]
pub struct Styles;

/// Width preset for [`Dialog()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DialogSize {
    /// Compact modal (`24rem`).
    Sm,
    /// Standard modal (`32rem`, default).
    #[default]
    Md,
    /// Wide modal (`42rem`).
    Lg,
    /// Extra-wide modal (`56rem`).
    Xl,
    /// Full-viewport modal.
    Full,
}

impl DialogSize {
    fn as_str(self) -> &'static str {
        match self {
            DialogSize::Sm => "sm",
            DialogSize::Md => "md",
            DialogSize::Lg => "lg",
            DialogSize::Xl => "xl",
            DialogSize::Full => "full",
        }
    }
}

/// Placement preset for [`Dialog()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DialogPlacement {
    /// Centered in the viewport (default).
    #[default]
    Center,
    /// Pinned near the top of the viewport (great for command/search modals).
    Top,
    /// Bottom sheet style (ideal on mobile touch devices).
    BottomSheet,
}

impl DialogPlacement {
    fn as_str(self) -> &'static str {
        match self {
            DialogPlacement::Center => "center",
            DialogPlacement::Top => "top",
            DialogPlacement::BottomSheet => "bottom-sheet",
        }
    }
}

/// Backdrop blur intensity for [`Dialog()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DialogBackdropBlur {
    /// No blur (default).
    #[default]
    None,
    /// Subtle backdrop blur (`4px`).
    Sm,
    /// Strong frosted backdrop blur (`10px`).
    Md,
}

impl DialogBackdropBlur {
    fn as_str(self) -> &'static str {
        match self {
            DialogBackdropBlur::None => "none",
            DialogBackdropBlur::Sm => "sm",
            DialogBackdropBlur::Md => "md",
        }
    }
}

/// Alignment and layout preset for [`DialogFooter()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum DialogFooterAlign {
    /// Right-aligned actions (default).
    #[default]
    End,
    /// Left-aligned actions.
    Start,
    /// Space-between (e.g., secondary/reset link on left, primary buttons on right).
    Between,
    /// Equal-width stretched buttons across the full footer width.
    Stretch,
}

impl DialogFooterAlign {
    fn as_str(self) -> &'static str {
        match self {
            DialogFooterAlign::End => "end",
            DialogFooterAlign::Start => "start",
            DialogFooterAlign::Between => "between",
            DialogFooterAlign::Stretch => "stretch",
        }
    }
}

/// Props for the styled [`Dialog()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct DialogProps {
    /// Optional DOM id.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,

    /// Whether the dialog traps focus as a modal (default `true`).
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub is_modal: ReadSignal<bool>,

    /// Controlled open state.
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,

    /// Initial open state when uncontrolled.
    #[props(default)]
    pub default_open: bool,

    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,

    /// Width preset (`Sm`, `Md`, `Lg`, `Xl`, `Full`).
    #[props(default)]
    pub size: DialogSize,

    /// Viewport placement (`Center`, `Top`, `BottomSheet`).
    #[props(default)]
    pub placement: DialogPlacement,

    /// Backdrop blur intensity (`None`, `Sm`, `Md`).
    #[props(default)]
    pub backdrop_blur: DialogBackdropBlur,

    /// Whether clicking the backdrop closes the dialog (default `true`).
    #[props(default = true)]
    pub close_on_backdrop_click: bool,

    /// Render a built-in top-right close (`×`) button automatically.
    #[props(default)]
    pub show_close_button: bool,

    /// Render a built-in expand/restore fullscreen toggle button in the top-right action bar.
    #[props(default)]
    pub maximizable: bool,

    /// Initial maximized state when `maximizable` is enabled.
    #[props(default)]
    pub default_maximized: bool,

    /// Optional callback fired whenever the maximized state toggles.
    #[props(default)]
    pub on_maximized_change: Option<Callback<bool>>,

    /// Show a frosted loading spinner overlay over the dialog body while async work runs.
    #[props(default)]
    pub loading: bool,

    /// Optional status text displayed beneath the loading spinner overlay.
    #[props(default)]
    pub loading_text: Option<String>,

    /// Optional top progress bar percentage (`0.0..=100.0`). Pass `Some(f64::NAN)` for indeterminate shimmer.
    #[props(default)]
    pub progress: Option<f64>,

    /// Accessible label for the built-in close button (defaults to `"Close dialog"`).
    #[props(default)]
    pub close_label: Option<String>,

    /// Accessible label for the maximize/restore button (defaults to `"Toggle full screen"`).
    #[props(default)]
    pub maximize_label: Option<String>,

    /// Additional HTML attributes applied to the dialog popup.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Dialog content.
    pub children: Element,
}

#[component]
pub fn Dialog(props: DialogProps) -> Element {
    let mut is_maximized = use_signal(|| props.default_maximized);
    let effective_size = if is_maximized() {
        DialogSize::Full
    } else {
        props.size
    };

    let base = attributes!(div {
        class: Styles::dx_dialog,
        "data-size": effective_size.as_str(),
        "data-placement": if is_maximized() { "center" } else { props.placement.as_str() },
        "data-maximized": if is_maximized() { "true" } else { "false" },
        "data-loading": if props.loading { "true" } else { "false" },
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    let close_aria = props
        .close_label
        .unwrap_or_else(|| "Close dialog".to_string());
    let max_aria = props
        .maximize_label
        .unwrap_or_else(|| "Toggle full screen".to_string());
    let on_maximized_change = props.on_maximized_change;

    rsx! {
        Dialog::Root {
            modal: props.is_modal,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            Dialog::Backdrop {
                class: Styles::dx_dialog_backdrop,
                close_on_click: props.close_on_backdrop_click && !props.loading,
                "data-blur": props.backdrop_blur.as_str(),
                Dialog::Popup {
                    id: props.id,
                    class: None,
                    close_on_escape: !props.loading,
                    close_on_outside_click: props.close_on_backdrop_click && !props.loading,
                    attributes: merged,
                    if let Some(pct) = props.progress {
                        div {
                            class: Styles::dx_dialog_progress,
                            role: "progressbar",
                            aria_valuemin: "0",
                            aria_valuemax: "100",
                            aria_valuenow: if pct.is_finite() { Some(format!("{:.0}", pct.clamp(0.0, 100.0))) } else { None },
                            if pct.is_finite() {
                                div {
                                    class: Styles::dx_dialog_progress_fill,
                                    style: format!("width: {:.1}%;", pct.clamp(0.0, 100.0)),
                                }
                            } else {
                                div { class: Styles::dx_dialog_progress_indeterminate }
                            }
                        }
                    }
                    if props.maximizable || props.show_close_button {
                        div { class: Styles::dx_dialog_window_controls,
                            if props.maximizable {
                                button {
                                    r#type: "button",
                                    class: Styles::dx_dialog_icon_btn,
                                    aria_label: max_aria,
                                    aria_pressed: is_maximized(),
                                    onclick: move |_| {
                                        let next = !is_maximized();
                                        is_maximized.set(next);
                                        if let Some(cb) = &on_maximized_change {
                                            cb.call(next);
                                        }
                                    },
                                    if is_maximized() {
                                        Minimize2 { size: "1rem" }
                                    } else {
                                        Maximize2 { size: "1rem" }
                                    }
                                }
                            }
                            if props.show_close_button {
                                Dialog::Close {
                                    disabled: props.loading,
                                    attributes: attributes!(button {
                                        class: Styles::dx_dialog_icon_btn,
                                        aria_label: close_aria,
                                    }),
                                    X { size: "1.125rem" }
                                }
                            }
                        }
                    }
                    {props.children}
                    if props.loading {
                        div {
                            class: Styles::dx_dialog_loading_overlay,
                            role: "status",
                            aria_live: "polite",
                            span { class: Styles::dx_dialog_spinner, aria_hidden: "true" }
                            if let Some(text) = props.loading_text {
                                span { class: Styles::dx_dialog_loading_text, "{text}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Sticky header container inside [`Dialog()`].
#[component]
pub fn DialogHeader(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_dialog_header,
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

/// Scrollable body container inside [`Dialog()`] with contained touch overscroll.
#[component]
pub fn DialogBody(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_dialog_body,
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

/// Sticky footer container for primary/secondary actions inside [`Dialog()`].
#[component]
pub fn DialogFooter(
    #[props(default)] align: DialogFooterAlign,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_dialog_footer,
        "data-align": align.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

/// Accessible close button inside [`Dialog()`].
#[component]
pub fn DialogClose(
    #[props(default)] on_click: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)]
    #[props(extends = button)]
    attributes: Vec<Attribute>,
    #[props(default)] children: Element,
) -> Element {
    let base = attributes!(button {
        class: Styles::dx_dialog_close,
    });
    let merged = merge_attributes(vec![base, attributes]);
    let has_children = children != VNode::empty();
    let onclick = Callback::new(move |evt: MouseEvent| {
        if let Some(cb) = &on_click {
            cb.call(evt);
        }
    });

    rsx! {
        Dialog::Close {
            onclick,
            attributes: merged,
            if has_children {
                {children}
            } else {
                X { size: "1.125rem" }
            }
        }
    }
}

#[component]
pub fn DialogTitle(props: Dialog::TitleProps) -> Element {
    let base = attributes!(h2 {
        class: Styles::dx_dialog_title,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Dialog::Title {
            id: props.id,
            attributes: merged,
            {props.children}
        }
    }
}

#[component]
pub fn DialogDescription(props: Dialog::DescriptionProps) -> Element {
    let base = attributes!(p {
        class: Styles::dx_dialog_description,
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        Dialog::Description {
            id: props.id,
            attributes: merged,
            {props.children}
        }
    }
}
