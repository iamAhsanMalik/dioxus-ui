use dioxus::prelude::*;
use dioxus_primitives::Progress;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

#[css_module("/src/components/progress/style.css")]
pub struct Styles;

/// Semantic tone for [`Progress()`] and [`CircularProgress`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ProgressTone {
    #[default]
    Default,
    Success,
    Warning,
    Error,
    Info,
}

impl ProgressTone {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Info => "info",
        }
    }
}

/// Height preset for linear [`Progress()`].
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ProgressSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ProgressSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Props for styled [`Progress()`].
#[derive(Props, Clone, PartialEq)]
pub struct ProgressProps {
    /// Current progress value (`None` = indeterminate shimmer).
    pub value: ReadSignal<Option<f64>>,
    /// Optional buffered value (e.g. media stream buffering).
    #[props(default)]
    pub buffered: ReadSignal<Option<f64>>,
    /// Maximum value. Defaults to `100.0`.
    #[props(default = ReadSignal::new(Signal::new(100.0)))]
    pub max: ReadSignal<f64>,
    /// Semantic color tone.
    #[props(default)]
    pub tone: ProgressTone,
    /// Track thickness preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: ProgressSize,
    /// Render diagonal stripes on the active indicator.
    #[props(default = false)]
    pub striped: bool,
    /// Animate stripes continuously when `striped` is enabled.
    #[props(default = false)]
    pub animated: bool,
    /// Show formatted percentage label next to the bar.
    #[props(default = false)]
    pub show_value: bool,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

#[component]
pub fn Progress(props: ProgressProps) -> Element {
    let base = attributes!(div {
        class: Styles::dx_progress,
        "data-tone": props.tone.as_str(),
        "data-size": props.size.as_str(),
        "data-striped": props.striped.then_some("true"),
        "data-animated": props.animated.then_some("true"),
    });
    let merged = merge_attributes(vec![base, props.attributes]);
    let pct_text = (props.value)().map(|v| {
        let max = (props.max)();
        let pct = if !max.is_finite() || max <= 0.0 || !v.is_finite() {
            0
        } else {
            ((v / max) * 100.0).clamp(0.0, 100.0).round() as u32
        };
        format!("{pct}%")
    });

    if props.show_value {
        rsx! {
            div { class: Styles::dx_progress_row,
                Progress::Root {
                    value: props.value,
                    buffered: props.buffered,
                    max: props.max,
                    attributes: merged,
                    if (props.buffered)().is_some() {
                        Progress::Buffer { class: Styles::dx_progress_buffer }
                    }
                    Progress::Indicator { class: Styles::dx_progress_indicator }
                    {props.children}
                }
                if let Some(txt) = pct_text {
                    span { class: Styles::dx_progress_value, "{txt}" }
                }
            }
        }
    } else {
        rsx! {
            Progress::Root {
                value: props.value,
                buffered: props.buffered,
                max: props.max,
                attributes: merged,
                if (props.buffered)().is_some() {
                    Progress::Buffer { class: Styles::dx_progress_buffer }
                }
                Progress::Indicator { class: Styles::dx_progress_indicator }
                {props.children}
            }
        }
    }
}

/// Styled circular SVG progress ring supporting determinate, indeterminate, tones, and center label.
#[component]
pub fn CircularProgress(
    value: ReadSignal<Option<f64>>,
    #[props(default = ReadSignal::new(Signal::new(100.0)))] max: ReadSignal<f64>,
    #[props(default = 52)] size: u32,
    #[props(default = 4.5)] stroke_width: f64,
    #[props(default)] tone: ProgressTone,
    #[props(default = true)] show_value: bool,
    #[props(default = "Progress".to_string())] aria_label: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    #[props(default)] children: Option<Element>,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_progress_circular,
        "data-tone": tone.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    let center = children.or_else(|| {
        if show_value {
            value().map(|v| {
                let m = max();
                let pct = if !m.is_finite() || m <= 0.0 || !v.is_finite() {
                    0
                } else {
                    ((v / m) * 100.0).clamp(0.0, 100.0).round() as u32
                };
                rsx! { "{pct}%" }
            })
        } else {
            None
        }
    });

    rsx! {
        Progress::Circular {
            value,
            max,
            size,
            stroke_width,
            aria_label,
            attributes: merged,
            children: center,
        }
    }
}
