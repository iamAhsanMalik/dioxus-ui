//! Accessible meter primitive representing a scalar measurement within a known range.

use crate::{use_id_or, use_unique_id};
use dioxus_core::prelude::*;

#[derive(Clone, Copy)]
struct MeterCtx {
    value: ReadSignal<f64>,
    min: ReadSignal<f64>,
    max: ReadSignal<f64>,
    percentage: Memo<f64>,
    label_id: Memo<String>,
    has_label: Signal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Current numeric value.
    pub value: ReadSignal<f64>,

    /// Minimum range value (defaults to `0.0`).
    #[props(default = ReadSignal::new(Signal::new(0.0)))]
    pub min: ReadSignal<f64>,

    /// Maximum range value (defaults to `100.0`).
    #[props(default = ReadSignal::new(Signal::new(100.0)))]
    pub max: ReadSignal<f64>,

    /// Optional low threshold for semantic optimum evaluation.
    #[props(default)]
    pub low: ReadSignal<Option<f64>>,

    /// Optional high threshold for semantic optimum evaluation.
    #[props(default)]
    pub high: ReadSignal<Option<f64>>,

    /// Optional optimum value for semantic optimum evaluation (`data-optimum`).
    #[props(default)]
    pub optimum: ReadSignal<Option<f64>>,

    /// Optional accessible value text override for `aria-valuetext`.
    #[props(default)]
    pub aria_valuetext: ReadSignal<Option<String>>,

    /// Optional ID for the meter label element.
    #[props(default)]
    pub label_id: ReadSignal<Option<String>>,

    /// Additional attributes applied to the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Meter parts (`Label`, `Value`, `Track`, `Indicator`).
    pub children: Element,
}

fn finite_or_zero(v: f64) -> f64 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

fn compute_optimum_state(
    value: f64,
    min: f64,
    max: f64,
    low: Option<f64>,
    high: Option<f64>,
    optimum: Option<f64>,
) -> Option<&'static str> {
    if !min.is_finite() || !max.is_finite() || max <= min || !value.is_finite() {
        return None;
    }
    let opt = optimum.filter(|v| v.is_finite())?;
    let lo = low.filter(|v| v.is_finite()).unwrap_or(min).clamp(min, max);
    let hi = high.filter(|v| v.is_finite()).unwrap_or(max).clamp(lo, max);
    let val = value.clamp(min, max);

    if opt < lo {
        if val < lo {
            Some("optimum")
        } else if val <= hi {
            Some("suboptimum")
        } else {
            Some("even-less-good")
        }
    } else if opt > hi {
        if val > hi {
            Some("optimum")
        } else if val >= lo {
            Some("suboptimum")
        } else {
            Some("even-less-good")
        }
    } else if val >= lo && val <= hi {
        Some("optimum")
    } else {
        Some("suboptimum")
    }
}

/// Graphical display of a numeric value within a known range (`role="meter"`).
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Meter;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Meter::Root {
///             value: 64.0,
///             Meter::Label { "Storage used" }
///             Meter::Value {}
///             Meter::Track {
///                 Meter::Indicator {}
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let gen_id = use_unique_id();
    let label_id = use_id_or(gen_id, props.label_id);
    let has_label = use_signal(|| false);

    let percentage = use_memo(move || {
        let min = finite_or_zero((props.min)());
        let max = finite_or_zero((props.max)());
        let val = finite_or_zero((props.value)());
        let span = max - min;
        if !span.is_finite() || span <= 0.0 {
            0.0
        } else {
            ((val - min) / span).clamp(0.0, 1.0) * 100.0
        }
    });

    use_context_provider(|| MeterCtx {
        value: props.value,
        min: props.min,
        max: props.max,
        percentage,
        label_id,
        has_label,
    });

    let val = finite_or_zero((props.value)());
    let min = finite_or_zero((props.min)());
    let max = finite_or_zero((props.max)());
    let pct = percentage();
    let optimum_state = compute_optimum_state(
        val,
        min,
        max,
        (props.low)(),
        (props.high)(),
        (props.optimum)(),
    );
    let valuetext = (props.aria_valuetext)().unwrap_or_else(|| format!("{}%", pct.round() as i64));

    rsx! {
        div {
            role: "meter",
            aria_valuenow: "{val}",
            aria_valuemin: "{min}",
            aria_valuemax: "{max}",
            aria_valuetext: valuetext,
            aria_labelledby: if has_label() { Some(label_id()) } else { None },
            "data-value": "{val}",
            "data-min": "{min}",
            "data-max": "{max}",
            "data-optimum": optimum_state,
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Label`].
#[derive(Props, Clone, PartialEq)]
pub struct LabelProps {
    /// Additional attributes applied to the label element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Label content.
    pub children: Element,
}

/// Accessible label linked to [`Root`] via `aria-labelledby`.
#[component]
pub fn Label(props: LabelProps) -> Element {
    let mut ctx: MeterCtx = use_context();
    use_hook(move || ctx.has_label.set(true));
    use_drop(move || ctx.has_label.set(false));

    rsx! {
        span {
            id: (ctx.label_id)(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Value`].
#[derive(Props, Clone, PartialEq)]
pub struct ValueProps {
    /// Additional attributes applied to the value element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom value display; defaults to formatted percentage.
    #[props(default)]
    pub children: Element,
}

/// Text representation of the current meter value.
#[component]
pub fn Value(props: ValueProps) -> Element {
    let ctx: MeterCtx = use_context();
    let pct = (ctx.percentage)().round() as i64;
    let has_children = props.children != VNode::empty();

    rsx! {
        span {
            aria_hidden: "true",
            ..props.attributes,
            if has_children {
                {props.children}
            } else {
                "{pct}%"
            }
        }
    }
}

/// Props for [`Track`].
#[derive(Props, Clone, PartialEq)]
pub struct TrackProps {
    /// Additional attributes applied to the track element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Track contents (typically [`Indicator`]).
    pub children: Element,
}

/// Background track container for [`Indicator`].
#[component]
pub fn Track(props: TrackProps) -> Element {
    rsx! {
        div {
            "data-meter-track": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Additional attributes applied to the indicator element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Filled bar showing the meter's current percentage via inline width style.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx: MeterCtx = use_context();
    let pct = (ctx.percentage)();
    let min = (ctx.min)();
    let max = (ctx.max)();
    let val = (ctx.value)();

    rsx! {
        div {
            "data-meter-indicator": "true",
            "data-value": "{val}",
            "data-min": "{min}",
            "data-max": "{max}",
            style: "width: {pct}%;",
            ..props.attributes,
        }
    }
}
