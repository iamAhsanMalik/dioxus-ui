//! Defines the [`Root`] component and its sub-components, which provide a notification system
//! supporting status variants, spinner, multiple progress modes (`Linear`, `Circular`,
//! `Indeterminate`, `Countdown`), live in-place updates, primary/secondary actions, and 6 screen positions.

use crate::{
    portal::{use_portal, PortalIn, PortalOut},
    use_global_keydown_listener, use_unique_id,
};
use dioxus_core::prelude::*;
use dioxus_timers::use_timeout;
use std::collections::VecDeque;
use std::time::Duration;

/// Visual status variants for a toast notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastType {
    /// A success toast.
    Success,
    /// An error toast.
    Error,
    /// A warning toast.
    Warning,
    /// An informational toast.
    Info,
    /// An in-progress loading toast (renders with spinner and defaults to permanent).
    Loading,
}

impl ToastType {
    /// Returns the `data-type` string attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            ToastType::Success => "success",
            ToastType::Error => "error",
            ToastType::Warning => "warning",
            ToastType::Info => "info",
            ToastType::Loading => "loading",
        }
    }
}

/// Visual surface style for a toast notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastVariant {
    /// Tinted soft surface (default).
    #[default]
    Soft,
    /// High-contrast solid status surface.
    Solid,
    /// Neutral surface with colored border and accent icon.
    Outline,
}

impl ToastVariant {
    /// Returns the `data-variant` string attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Soft => "soft",
            Self::Solid => "solid",
            Self::Outline => "outline",
        }
    }
}

/// Progress indicator rendering mode inside a toast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastProgressKind {
    /// Horizontal determinate bar (`0..=100%`).
    #[default]
    Linear,
    /// Compact circular SVG ring indicator (`0..=100%`).
    Circular,
    /// Animated indeterminate shimmer bar for unknown duration tasks.
    Indeterminate,
    /// Auto-dismiss countdown bar shrinking over the toast's `duration`.
    Countdown,
}

impl ToastProgressKind {
    /// Returns the `data-progress-kind` string attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Circular => "circular",
            Self::Indeterminate => "indeterminate",
            Self::Countdown => "countdown",
        }
    }
}

/// Screen placement for the toast viewport container.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastPosition {
    /// Top-left corner of the viewport.
    TopLeft,
    /// Top-center of the viewport.
    TopCenter,
    /// Top-right corner of the viewport.
    TopRight,
    /// Bottom-left corner of the viewport.
    BottomLeft,
    /// Bottom-center of the viewport.
    BottomCenter,
    /// Bottom-right corner of the viewport (default).
    #[default]
    BottomRight,
}

impl ToastPosition {
    /// Returns the `data-position` string attribute value.
    pub fn as_str(&self) -> &'static str {
        match self {
            ToastPosition::TopLeft => "top-left",
            ToastPosition::TopCenter => "top-center",
            ToastPosition::TopRight => "top-right",
            ToastPosition::BottomLeft => "bottom-left",
            ToastPosition::BottomCenter => "bottom-center",
            ToastPosition::BottomRight => "bottom-right",
        }
    }
}

/// Optional interactive action button rendered inside a toast.
#[derive(Clone, PartialEq)]
pub struct ToastAction {
    /// Visible button label (e.g. `"Undo"`, `"Retry"`, `"Open"`).
    pub label: String,
    /// Callback invoked when the user clicks the action button.
    pub on_click: Callback<MouseEvent>,
}

impl std::fmt::Debug for ToastAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToastAction")
            .field("label", &self.label)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq)]
struct ToastRecord {
    id: usize,
    title: String,
    description: Option<String>,
    toast_type: ToastType,
    variant: ToastVariant,
    duration: Option<Duration>,
    permanent: bool,
    show_spinner: bool,
    progress: Option<f32>,
    progress_kind: ToastProgressKind,
    show_progress_label: bool,
    dismissible: bool,
    action: Option<ToastAction>,
    secondary_action: Option<ToastAction>,
}

#[derive(Clone)]
struct ToastCtx {
    toasts: Signal<VecDeque<ToastRecord>>,
    default_duration: ReadSignal<Option<Duration>>,
    max_toasts: ReadSignal<usize>,
    remove_toast: Callback<usize>,
    focus_region: Callback,
}

/// The props for the [`Provider`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ProviderProps {
    /// The default duration for non-permanent toasts. Defaults to 5 seconds.
    #[props(default = ReadSignal::new(Signal::new(Some(Duration::from_secs(5)))))]
    pub default_duration: ReadSignal<Option<Duration>>,

    /// The maximum number of toasts to display at once. Defaults to 10.
    #[props(default = ReadSignal::new(Signal::new(10)))]
    pub max_toasts: ReadSignal<usize>,

    /// Screen position for the toast stack. Defaults to [`ToastPosition::BottomRight`].
    #[props(default)]
    pub position: ReadSignal<ToastPosition>,

    /// The callback to render a toast. Defaults to rendering the [`Root`] component.
    #[props(default = Callback::new(|props: RootProps| rsx! { Root { ..props } }))]
    pub render_toast: Callback<RootProps, Element>,

    /// Additional attributes to apply to the toast container element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the toast provider component.
    pub children: Element,
}

/// The props for the [`List`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Additional attributes to apply to the toast list element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the toast list element.
    pub children: Element,
}

/// The props for the [`ListItem`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ListItemProps {
    /// Additional attributes to apply to the toast list item element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the toast list item element.
    pub children: Element,
}

/// Toast viewport provider managing queue, portal rendering, and `F6` focus shortcut.
#[component]
pub fn Provider(props: ProviderProps) -> Element {
    let mut toasts = use_signal(VecDeque::new);
    let portal = use_portal();

    let remove_toast = use_callback(move |id: usize| {
        let mut toasts_vec = toasts.write();
        if let Some(pos) = toasts_vec.iter().position(|t: &ToastRecord| t.id == id) {
            toasts_vec.remove(pos);
        }
    });

    let toast_list = use_memo(move || {
        let toasts_vec = toasts.read();
        toasts_vec.iter().cloned().collect::<Vec<_>>()
    });
    let length = toast_list.len();

    let mut region_ref: Signal<Option<std::rc::Rc<MountedData>>> = use_signal(|| None);

    let focus_region = use_callback(move |_| {
        let Some(region_ref) = region_ref() else {
            return;
        };
        spawn(async move {
            _ = region_ref.set_focus(true).await;
        });
    });

    use_global_keydown_listener("F6", move || focus_region(()));

    let ctx = use_context_provider(|| ToastCtx {
        toasts,
        default_duration: props.default_duration,
        max_toasts: props.max_toasts,
        remove_toast,
        focus_region,
    });

    let position = (props.position)();

    rsx! {
        {props.children}

        PortalIn { portal,
            div {
                role: "region",
                aria_label: "{length} notifications",
                tabindex: "-1",
                "data-position": position.as_str(),
                style: "--toast-count: {length}",
                onmounted: move |e| {
                    region_ref.set(Some(e.data()));
                },
                ..props.attributes,

                List {
                    for (index, toast) in toast_list.read().iter().rev().enumerate() {
                        ListItem {
                            key: "{toast.id}",
                            RenderToast {
                                toast: toast.clone(),
                                index,
                                render_toast: props.render_toast,
                                remove_toast: ctx.remove_toast,
                            }
                        }
                    }
                }
            }
        }

        PortalOut { portal }
    }
}

#[component]
fn RenderToast(
    toast: ToastRecord,
    index: usize,
    render_toast: Callback<RootProps, Element>,
    remove_toast: Callback<usize>,
) -> Element {
    let toast_id = toast.id;
    let on_close = use_callback(move |_| remove_toast.call(toast_id));

    render_toast.call(RootProps {
        id: toast.id,
        index,
        title: toast.title,
        description: toast.description,
        toast_type: toast.toast_type,
        variant: toast.variant,
        permanent: toast.permanent,
        show_spinner: toast.show_spinner,
        progress: toast.progress,
        progress_kind: toast.progress_kind,
        show_progress_label: toast.show_progress_label,
        dismissible: toast.dismissible,
        action: toast.action,
        secondary_action: toast.secondary_action,
        on_close,
        duration: if toast.permanent {
            None
        } else {
            toast.duration
        },
        attributes: vec![],
        children: None,
    })
}

/// The ordered list containing rendered toasts.
#[component]
pub fn List(props: ListProps) -> Element {
    rsx! {
        ol {
            ..props.attributes,
            {props.children}
        }
    }
}

/// A list item wrapper for a rendered toast.
#[component]
pub fn ListItem(props: ListItemProps) -> Element {
    rsx! {
        li {
            ..props.attributes,
            {props.children}
        }
    }
}

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// The unique identifier for the toast.
    pub id: usize,
    /// The index of the toast in the list.
    pub index: usize,
    /// The title of the toast.
    pub title: String,
    /// An optional description for the toast.
    pub description: Option<String>,
    /// The status type of toast.
    pub toast_type: ToastType,
    /// Visual surface style (`Soft`, `Solid`, `Outline`).
    #[props(default)]
    pub variant: ToastVariant,
    /// Callback to handle the close action of the toast.
    pub on_close: Callback<MouseEvent>,
    /// Whether the toast is permanent (not auto-dismissed).
    #[props(default = false)]
    pub permanent: bool,
    /// Whether an inline activity spinner should be shown.
    #[props(default = false)]
    pub show_spinner: bool,
    /// Optional determinate progress value in `0.0..=100.0`.
    #[props(default)]
    pub progress: Option<f32>,
    /// Progress bar presentation mode (`Linear`, `Circular`, `Indeterminate`, `Countdown`).
    #[props(default)]
    pub progress_kind: ToastProgressKind,
    /// Whether to display a numeric percentage label alongside determinate progress.
    #[props(default = false)]
    pub show_progress_label: bool,
    /// Whether the close button is shown and user-dismissal is enabled.
    #[props(default = true)]
    pub dismissible: bool,
    /// Optional primary interactive action button.
    #[props(default)]
    pub action: Option<ToastAction>,
    /// Optional secondary interactive action button (e.g. `"Details"`, `"Dismiss"`).
    #[props(default)]
    pub secondary_action: Option<ToastAction>,
    /// The duration for which the toast is displayed.
    pub duration: Option<Duration>,
    /// Additional attributes to apply to the toast element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the toast element.
    #[props(default)]
    pub children: Option<Element>,
}

/// The props for the [`Content`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Additional attributes to apply to the toast content element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the toast content element.
    pub children: Element,
}

/// The props for the [`Title`] component.
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional attributes to apply to the toast title element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Additional children for the toast title element.
    #[props(default)]
    pub children: Option<Element>,
}

/// The props for the [`Description`] component.
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional attributes to apply to the toast description element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Additional children for the toast description element.
    #[props(default)]
    pub children: Option<Element>,
}

/// The props for the [`Progress`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ProgressProps {
    /// Additional attributes to apply to the toast progress container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom children overriding the default progress rendering.
    #[props(default)]
    pub children: Option<Element>,
}

/// The props for the [`Action()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct ActionProps {
    /// Render the secondary action instead of the primary action when `true`.
    #[props(default = false)]
    pub secondary: bool,
    /// Additional attributes to apply to the action button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom children overriding the action label.
    #[props(default)]
    pub children: Option<Element>,
}

/// The props for the [`Close`] component.
#[derive(Props, Clone, PartialEq)]
pub struct CloseProps {
    /// Additional attributes to apply to the toast close button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the toast close button.
    #[props(default)]
    pub children: Option<Element>,
}

#[derive(Clone)]
struct ToastRenderCtx {
    label_id: String,
    description_id: Option<String>,
    title: String,
    description: Option<String>,
    progress: Option<f32>,
    progress_kind: ToastProgressKind,
    show_progress_label: bool,
    duration_ms: Option<u128>,
    dismissible: bool,
    action: Option<ToastAction>,
    secondary_action: Option<ToastAction>,
    on_close: Callback<MouseEvent>,
}

/// An individual toast notification supporting status, spinner, multiple progress modes, and actions.
#[component]
pub fn Root(props: RootProps) -> Element {
    let toast_id = use_unique_id();
    let id = use_memo(move || format!("toast-{toast_id}"));
    let label_id = format!("{id}-label");
    let description_id = props
        .description
        .as_ref()
        .map(|_| format!("{id}-description"));

    let ctx = use_context::<ToastCtx>();
    let duration_ms = props.duration.map(|d| d.as_millis());
    let has_progress = props.progress.is_some()
        || matches!(
            props.progress_kind,
            ToastProgressKind::Indeterminate | ToastProgressKind::Countdown
        );

    use_context_provider(|| ToastRenderCtx {
        label_id: label_id.clone(),
        description_id: description_id.clone(),
        title: props.title.clone(),
        description: props.description.clone(),
        progress: props.progress,
        progress_kind: props.progress_kind,
        show_progress_label: props.show_progress_label,
        duration_ms,
        dismissible: props.dismissible,
        action: props.action.clone(),
        secondary_action: props.secondary_action.clone(),
        on_close: props.on_close,
    });

    let should_auto_dismiss = !props.permanent && props.duration.is_some();
    let timeout_duration = props.duration.unwrap_or(Duration::ZERO);
    let mut active_auto_dismiss = use_signal(|| should_auto_dismiss);
    let toast_num_id = props.id;
    let remove_toast = ctx.remove_toast;
    let timeout = use_timeout(timeout_duration, move |()| {
        if active_auto_dismiss() {
            remove_toast.call(toast_num_id);
        }
    });
    use_effect(use_reactive!(|(should_auto_dismiss, timeout_duration)| {
        active_auto_dismiss.set(should_auto_dismiss);
        if should_auto_dismiss && !timeout_duration.is_zero() {
            timeout.action(());
        }
    }));

    let children = props.children.unwrap_or_else(|| {
        rsx! {
            Content {
                Title {}
                Description {}
                Progress {}
            }
            Action {}
            Action { secondary: true }
            Close {}
        }
    });

    let mut style = format!("--toast-index: {};", props.index);
    if let Some(p) = props.progress {
        style.push_str(&format!(" --toast-progress: {:.1}%;", p.clamp(0.0, 100.0)));
    }
    if let Some(ms) = duration_ms {
        style.push_str(&format!(" --toast-duration: {ms}ms;"));
    }

    rsx! {
        div {
            id,
            role: "alertdialog",
            aria_labelledby: "{label_id}",
            aria_describedby: description_id,
            aria_modal: "false",
            aria_busy: props.show_spinner.then_some("true"),
            tabindex: "0",

            "data-type": props.toast_type.as_str(),
            "data-variant": props.variant.as_str(),
            "data-permanent": props.permanent,
            "data-spinner": props.show_spinner.then_some("true"),
            "data-has-progress": has_progress.then_some("true"),
            "data-progress-kind": has_progress.then_some(props.progress_kind.as_str()),
            "data-toast-even": props.index.is_multiple_of(2).then_some("true"),
            "data-toast-odd": (!props.index.is_multiple_of(2)).then_some("true"),
            "data-top": (props.index == 0).then_some("true"),
            style: "{style}",
            ..props.attributes,

            {children}
        }
    }
}

/// The content wrapper inside a toast.
#[component]
pub fn Content(props: ContentProps) -> Element {
    rsx! {
        div {
            role: "alert",
            aria_atomic: "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// The title element inside a toast.
#[component]
pub fn Title(props: TitleProps) -> Element {
    let ctx = use_context::<ToastRenderCtx>();
    let children = props.children.unwrap_or_else(|| {
        let title = ctx.title.clone();
        rsx! { {title} }
    });

    rsx! {
        div {
            id: ctx.label_id,
            ..props.attributes,
            {children}
        }
    }
}

/// The description element inside a toast.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let ctx = use_context::<ToastRenderCtx>();
    let Some(id) = ctx.description_id else {
        return rsx! {};
    };
    let children = props.children.unwrap_or_else(|| {
        let description = ctx.description.unwrap_or_default();
        rsx! { {description} }
    });

    rsx! {
        div {
            id,
            ..props.attributes,
            {children}
        }
    }
}

/// Progress indicator rendered inside a toast (`Linear`, `Circular`, `Indeterminate`, or `Countdown`).
#[component]
pub fn Progress(props: ProgressProps) -> Element {
    let ctx = use_context::<ToastRenderCtx>();
    let kind = ctx.progress_kind;
    let should_render = ctx.progress.is_some()
        || matches!(
            kind,
            ToastProgressKind::Indeterminate | ToastProgressKind::Countdown
        );
    if !should_render {
        return rsx! {};
    }

    let pct = ctx.progress.unwrap_or(0.0).clamp(0.0, 100.0);
    let show_label = ctx.show_progress_label && ctx.progress.is_some();

    let default_body = match kind {
        ToastProgressKind::Circular => {
            let circumference = 50.265f32; // 2 * pi * 8
            let dashoffset = circumference * (1.0 - pct / 100.0);
            rsx! {
                svg {
                    width: "20",
                    height: "20",
                    view_box: "0 0 20 20",
                    "aria-hidden": "true",
                    circle {
                        cx: "10",
                        cy: "10",
                        r: "8",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_opacity: "0.25",
                        stroke_width: "2.5",
                    }
                    circle {
                        cx: "10",
                        cy: "10",
                        r: "8",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2.5",
                        stroke_linecap: "round",
                        stroke_dasharray: "{circumference:.2}",
                        stroke_dashoffset: "{dashoffset:.2}",
                        transform: "rotate(-90 10 10)",
                    }
                }
                if show_label {
                    span { "data-toast-progress-label": "true", "{pct:.0}%" }
                }
            }
        }
        ToastProgressKind::Indeterminate => rsx! {
            div { "data-toast-progress-indeterminate": "true" }
        },
        ToastProgressKind::Countdown => {
            let ms = ctx.duration_ms.unwrap_or(5000);
            rsx! {
                div {
                    "data-toast-progress-countdown": "true",
                    style: "animation-duration: {ms}ms;",
                }
            }
        }
        ToastProgressKind::Linear => rsx! {
            div {
                "data-toast-progress-track": "true",
                div {
                    "data-toast-progress-fill": "true",
                    style: "width: {pct:.1}%",
                }
            }
            if show_label {
                span { "data-toast-progress-label": "true", "{pct:.0}%" }
            }
        },
    };

    let children = props.children.unwrap_or(default_body);

    rsx! {
        div {
            role: "progressbar",
            "data-progress-kind": kind.as_str(),
            aria_valuemin: "0",
            aria_valuemax: "100",
            aria_valuenow: if kind == ToastProgressKind::Indeterminate { None } else { Some(format!("{pct:.0}")) },
            ..props.attributes,
            {children}
        }
    }
}

/// Optional interactive action button inside a toast (primary or secondary).
#[component]
pub fn Action(props: ActionProps) -> Element {
    let ctx = use_context::<ToastRenderCtx>();
    let action = if props.secondary {
        ctx.secondary_action
    } else {
        ctx.action
    };
    let Some(action) = action else {
        return rsx! {};
    };
    let label = action.label;
    let on_click = action.on_click;
    let children = props.children.unwrap_or_else(|| rsx! { {label} });

    rsx! {
        button {
            type: "button",
            "data-toast-action-kind": if props.secondary { "secondary" } else { "primary" },
            onclick: move |e| on_click.call(e),
            ..props.attributes,
            {children}
        }
    }
}

/// The close button inside a toast.
#[component]
pub fn Close(props: CloseProps) -> Element {
    let ctx = use_context::<ToastCtx>();
    let render_ctx = use_context::<ToastRenderCtx>();
    if !render_ctx.dismissible {
        return rsx! {};
    }
    let children = props.children.unwrap_or_else(|| rsx! { "×" });

    rsx! {
        button {
            aria_label: "close",
            type: "button",
            onclick: move |e| {
                ctx.focus_region.call(());
                render_ctx.on_close.call(e);
            },
            ..props.attributes,
            {children}
        }
    }
}

/// Options for customizing a toast dispatched from [`Toasts`].
#[derive(Clone)]
pub struct ToastOptions {
    description: Option<String>,
    variant: ToastVariant,
    duration: Option<Duration>,
    permanent: bool,
    show_spinner: Option<bool>,
    progress: Option<f32>,
    progress_kind: ToastProgressKind,
    show_progress_label: bool,
    dismissible: bool,
    action: Option<ToastAction>,
    secondary_action: Option<ToastAction>,
}

impl Default for ToastOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl ToastOptions {
    /// Create a new `ToastOptions` with sensible defaults.
    pub fn new() -> Self {
        Self {
            description: None,
            variant: ToastVariant::Soft,
            duration: None,
            permanent: false,
            show_spinner: None,
            progress: None,
            progress_kind: ToastProgressKind::Linear,
            show_progress_label: false,
            dismissible: true,
            action: None,
            secondary_action: None,
        }
    }

    /// Set the description for the toast.
    pub fn description(mut self, description: impl ToString) -> Self {
        self.description = Some(description.to_string());
        self
    }

    /// Set the visual surface style (`Soft`, `Solid`, `Outline`).
    pub fn variant(mut self, variant: ToastVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set the duration for the toast.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Set whether the toast is permanent.
    pub fn permanent(mut self, permanent: bool) -> Self {
        self.permanent = permanent;
        self
    }

    /// Explicitly show or hide an activity spinner on this toast.
    pub fn spinner(mut self, show: bool) -> Self {
        self.show_spinner = Some(show);
        self
    }

    /// Set a determinate progress percentage (`0.0..=100.0`).
    pub fn progress(mut self, percent: f32) -> Self {
        self.progress = Some(percent.clamp(0.0, 100.0));
        self
    }

    /// Set the progress bar mode (`Linear`, `Circular`, `Indeterminate`, `Countdown`).
    pub fn progress_kind(mut self, kind: ToastProgressKind) -> Self {
        self.progress_kind = kind;
        self
    }

    /// Show or hide the numeric percentage label next to determinate progress.
    pub fn show_progress_label(mut self, show: bool) -> Self {
        self.show_progress_label = show;
        self
    }

    /// Set whether the user can dismiss this toast via its close button.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// Attach a primary interactive action button (e.g. `"Undo"`, `"Retry"`).
    pub fn action(mut self, label: impl ToString, on_click: Callback<MouseEvent>) -> Self {
        self.action = Some(ToastAction {
            label: label.to_string(),
            on_click,
        });
        self
    }

    /// Attach a secondary interactive action button (e.g. `"Details"`, `"Skip"`).
    pub fn secondary_action(
        mut self,
        label: impl ToString,
        on_click: Callback<MouseEvent>,
    ) -> Self {
        self.secondary_action = Some(ToastAction {
            label: label.to_string(),
            on_click,
        });
        self
    }
}

/// Partial update payload for mutating an existing toast in-place via [`Toasts::update`].
#[derive(Clone, Default)]
pub struct ToastUpdate {
    title: Option<String>,
    description: Option<Option<String>>,
    toast_type: Option<ToastType>,
    variant: Option<ToastVariant>,
    duration: Option<Option<Duration>>,
    permanent: Option<bool>,
    show_spinner: Option<bool>,
    progress: Option<Option<f32>>,
    progress_kind: Option<ToastProgressKind>,
    show_progress_label: Option<bool>,
    dismissible: Option<bool>,
    action: Option<Option<ToastAction>>,
    secondary_action: Option<Option<ToastAction>>,
}

impl ToastUpdate {
    /// Create an empty update payload.
    pub fn new() -> Self {
        Self::default()
    }

    /// Update the toast title.
    pub fn title(mut self, title: impl ToString) -> Self {
        self.title = Some(title.to_string());
        self
    }

    /// Update or clear the toast description.
    pub fn description(mut self, description: Option<impl ToString>) -> Self {
        self.description = Some(description.map(|d| d.to_string()));
        self
    }

    /// Transition the toast status type (e.g. `Loading` -> `Success` or `Error`).
    pub fn toast_type(mut self, toast_type: ToastType) -> Self {
        self.toast_type = Some(toast_type);
        self
    }

    /// Update the toast surface variant.
    pub fn variant(mut self, variant: ToastVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Update the auto-dismiss duration.
    pub fn duration(mut self, duration: Option<Duration>) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Toggle whether the toast is permanent.
    pub fn permanent(mut self, permanent: bool) -> Self {
        self.permanent = Some(permanent);
        self
    }

    /// Show or hide the spinner.
    pub fn spinner(mut self, show: bool) -> Self {
        self.show_spinner = Some(show);
        self
    }

    /// Update or clear the progress percentage (`Some(0.0..=100.0)` or `None`).
    pub fn progress(mut self, percent: Option<f32>) -> Self {
        self.progress = Some(percent.map(|p| p.clamp(0.0, 100.0)));
        self
    }

    /// Change the progress rendering mode.
    pub fn progress_kind(mut self, kind: ToastProgressKind) -> Self {
        self.progress_kind = Some(kind);
        self
    }

    /// Show or hide the percentage label.
    pub fn show_progress_label(mut self, show: bool) -> Self {
        self.show_progress_label = Some(show);
        self
    }

    /// Toggle whether the close button is shown.
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = Some(dismissible);
        self
    }

    /// Set or clear the primary action button.
    pub fn action(mut self, action: Option<ToastAction>) -> Self {
        self.action = Some(action);
        self
    }

    /// Set or clear the secondary action button.
    pub fn secondary_action(mut self, action: Option<ToastAction>) -> Self {
        self.secondary_action = Some(action);
        self
    }
}

/// The toast context provided by the [`use_toast`] hook.
#[derive(Clone, Copy)]
pub struct Toasts {
    toasts: Signal<VecDeque<ToastRecord>>,
    default_duration: ReadSignal<Option<Duration>>,
    max_toasts: ReadSignal<usize>,
    remove_toast: Callback<usize>,
}

impl Toasts {
    /// Send a toast to the associated [`Provider`] and return its unique toast ID.
    pub fn show(&self, title: String, toast_type: ToastType, options: ToastOptions) -> usize {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

        let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
        let is_loading = toast_type == ToastType::Loading;
        let permanent = options.permanent || is_loading;
        let show_spinner = options.show_spinner.unwrap_or(is_loading);
        let duration = if permanent {
            None
        } else {
            options.duration.or_else(|| (self.default_duration)())
        };

        let toast = ToastRecord {
            id,
            title,
            description: options.description,
            toast_type,
            variant: options.variant,
            duration,
            permanent,
            show_spinner,
            progress: options.progress,
            progress_kind: options.progress_kind,
            show_progress_label: options.show_progress_label,
            dismissible: options.dismissible,
            action: options.action,
            secondary_action: options.secondary_action,
        };

        let mut toasts_signal = self.toasts;
        let mut toasts_vec = toasts_signal.write();
        toasts_vec.push_back(toast);

        let max = (self.max_toasts)();
        while toasts_vec.len() > max {
            if let Some(pos) = toasts_vec.iter().position(|t| !t.permanent) {
                toasts_vec.remove(pos);
            } else {
                toasts_vec.pop_front();
            }
        }

        id
    }

    /// Update an active toast in-place.
    pub fn update(&self, id: usize, patch: ToastUpdate) {
        let mut toasts_signal = self.toasts;
        let mut toasts_vec = toasts_signal.write();
        if let Some(record) = toasts_vec.iter_mut().find(|t| t.id == id) {
            if let Some(title) = patch.title {
                record.title = title;
            }
            if let Some(description) = patch.description {
                record.description = description;
            }
            if let Some(toast_type) = patch.toast_type {
                record.toast_type = toast_type;
                if patch.show_spinner.is_none() {
                    record.show_spinner = toast_type == ToastType::Loading;
                }
            }
            if let Some(variant) = patch.variant {
                record.variant = variant;
            }
            if let Some(permanent) = patch.permanent {
                record.permanent = permanent;
            }
            if let Some(duration) = patch.duration {
                record.duration = if record.permanent { None } else { duration };
            } else if !record.permanent && record.duration.is_none() {
                record.duration = (self.default_duration)();
            }
            if let Some(show_spinner) = patch.show_spinner {
                record.show_spinner = show_spinner;
            }
            if let Some(progress) = patch.progress {
                record.progress = progress;
            }
            if let Some(kind) = patch.progress_kind {
                record.progress_kind = kind;
            }
            if let Some(show_label) = patch.show_progress_label {
                record.show_progress_label = show_label;
            }
            if let Some(dismissible) = patch.dismissible {
                record.dismissible = dismissible;
            }
            if let Some(action) = patch.action {
                record.action = action;
            }
            if let Some(sec) = patch.secondary_action {
                record.secondary_action = sec;
            }
        }
    }

    /// Dismiss a single toast by ID.
    pub fn dismiss(&self, id: usize) {
        self.remove_toast.call(id);
    }

    /// Dismiss all currently visible toasts.
    pub fn dismiss_all(&self) {
        let mut toasts_signal = self.toasts;
        toasts_signal.write().clear();
    }

    /// Create a new success toast and return its ID.
    pub fn success(&self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Success, options)
    }

    /// Create a new error toast and return its ID.
    pub fn error(&self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Error, options)
    }

    /// Create a new warning toast and return its ID.
    pub fn warning(&self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Warning, options)
    }

    /// Create a new info toast and return its ID.
    pub fn info(&self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Info, options)
    }

    /// Create a new loading toast (with spinner, permanent until updated/dismissed) and return its ID.
    pub fn loading(&self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Loading, options)
    }
}

/// The `use_toast` hook provides access to the [`Toasts`] API from the nearest [`Provider`].
pub fn use_toast() -> Toasts {
    use_hook(consume_toast)
}

/// Consume the toast context from the nearest [`Provider`].
pub fn consume_toast() -> Toasts {
    let ctx = consume_context::<ToastCtx>();
    Toasts {
        toasts: ctx.toasts,
        default_duration: ctx.default_duration,
        max_toasts: ctx.max_toasts,
        remove_toast: ctx.remove_toast,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus_core::html::{
        geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint},
        input_data::{MouseButton, MouseButtonSet},
        HasMouseData, InteractionElementOffset, InteractionLocation, ModifiersInteraction,
        PointerInteraction,
    };
    use std::cell::RefCell;
    use std::rc::Rc;

    struct TestClick;

    impl InteractionLocation for TestClick {
        fn client_coordinates(&self) -> ClientPoint {
            ClientPoint::default()
        }
        fn screen_coordinates(&self) -> ScreenPoint {
            ScreenPoint::default()
        }
        fn page_coordinates(&self) -> PagePoint {
            PagePoint::default()
        }
    }

    impl InteractionElementOffset for TestClick {
        fn element_coordinates(&self) -> ElementPoint {
            ElementPoint::default()
        }
    }

    impl ModifiersInteraction for TestClick {
        fn modifiers(&self) -> Modifiers {
            Modifiers::empty()
        }
    }

    impl PointerInteraction for TestClick {
        fn trigger_button(&self) -> Option<MouseButton> {
            Some(MouseButton::Primary)
        }
        fn held_buttons(&self) -> MouseButtonSet {
            MouseButtonSet::empty()
        }
    }

    impl HasMouseData for TestClick {
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
    }

    thread_local! {
        static RENDERED: RefCell<Vec<RootProps>> = const { RefCell::new(Vec::new()) };
    }

    fn rendered_toast(title: &str) -> RootProps {
        RENDERED.with(|rendered| {
            rendered
                .borrow()
                .iter()
                .rev()
                .find(|props| props.title == title)
                .cloned()
                .unwrap_or_else(|| panic!("toast {title:?} was not rendered"))
        })
    }

    #[component]
    fn TriggerToasts() -> Element {
        let toast_api = use_toast();
        use_hook(move || {
            for title in ["first", "second"] {
                toast_api.info(title.to_string(), ToastOptions::new().permanent(true));
            }
        });
        rsx! {}
    }

    #[component]
    fn TriggerProgressVariants() -> Element {
        let api = use_toast();
        use_hook(move || {
            let id = api.loading(
                "Uploading media.mkv".to_string(),
                ToastOptions::new()
                    .description("35% complete")
                    .progress(35.0)
                    .progress_kind(ToastProgressKind::Circular)
                    .show_progress_label(true)
                    .variant(ToastVariant::Outline),
            );
            api.update(
                id,
                ToastUpdate::new()
                    .description(Some("72% complete"))
                    .progress(Some(72.0)),
            );
            api.info(
                "Auto-closing".to_string(),
                ToastOptions::new()
                    .progress_kind(ToastProgressKind::Countdown)
                    .secondary_action("Details", Callback::new(|_| {})),
            );
        });
        rsx! {}
    }

    fn render(dom: &mut VirtualDom) -> String {
        dom.mark_all_dirty();
        dom.render_immediate_to_vec();
        dioxus_ssr::render(dom)
    }

    #[test]
    fn on_close_is_stable_across_renders_and_removes_its_toast() {
        RENDERED.with(|rendered| rendered.borrow_mut().clear());
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Provider {
                    render_toast: Callback::new(|props: RootProps| {
                        RENDERED.with(|rendered| rendered.borrow_mut().push(props.clone()));
                        rsx! { span { "{props.title}" } }
                    }),
                    TriggerToasts {}
                }
            }
        });
        dom.rebuild_in_place();
        let html = render(&mut dom);
        assert!(html.contains("first") && html.contains("second"));

        let first = rendered_toast("first");
        render(&mut dom);
        assert!(rendered_toast("first").on_close == first.on_close);
        assert!(rendered_toast("second").on_close != first.on_close);

        dom.in_runtime(|| {
            first
                .on_close
                .call(Event::new(Rc::new(MouseData::new(TestClick)), false));
        });
        let html = render(&mut dom);
        assert!(!html.contains("first"));
        assert!(html.contains("second"));
    }

    #[test]
    fn loading_circular_countdown_progress_and_variant_work() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Provider {
                    position: ToastPosition::TopCenter,
                    TriggerProgressVariants {}
                }
            }
        });
        dom.rebuild_in_place();
        let html = render(&mut dom);
        assert!(html.contains(r#"data-position="top-center""#));
        assert!(html.contains(r#"data-variant="outline""#));
        assert!(html.contains(r#"data-progress-kind="circular""#));
        assert!(html.contains(r#"data-progress-kind="countdown""#));
        assert!(html.contains("72%"));
        assert!(html.contains("Details"));
    }
}
