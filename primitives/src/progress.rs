//! Defines the [`Root`] component and its sub-components (`Indicator`, `Buffer`, `Circular`).

use dioxus_core::prelude::*;

/// The props for the [`Root`] component.
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// The current progress value, between 0 and max. `None` puts the bar in indeterminate mode.
    pub value: ReadSignal<Option<f64>>,

    /// Optional secondary buffered value (e.g. media stream buffer) between 0 and max.
    #[props(default)]
    pub buffered: ReadSignal<Option<f64>>,

    /// The maximum value. Defaults to 100.
    #[props(default = ReadSignal::new(Signal::new(100.0)))]
    pub max: ReadSignal<f64>,

    /// Additional attributes to apply to the progress element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// The children of the progress component.
    #[props(default)]
    pub children: Element,
}

/// # Root
///
/// The `Root` component shows the progress of an operation (determinate, indeterminate, or buffered).
#[component]
pub fn Root(props: RootProps) -> Element {
    let percentage = use_memo(move || {
        props.value.cloned().map(|v| {
            let max = (props.max)();
            if !max.is_finite() || max <= 0.0 || !v.is_finite() {
                0.0
            } else {
                ((v / max) * 100.0).clamp(0.0, 100.0)
            }
        })
    });

    let buffered_pct = use_memo(move || {
        props.buffered.cloned().map(|b| {
            let max = (props.max)();
            if !max.is_finite() || max <= 0.0 || !b.is_finite() {
                0.0
            } else {
                ((b / max) * 100.0).clamp(0.0, 100.0)
            }
        })
    });

    let state = use_memo(move || match (props.value.cloned(), (props.max)()) {
        (Some(v), max) if max.is_finite() && max > 0.0 && v >= max => "complete",
        (Some(_), _) => "loading",
        (None, _) => "indeterminate",
    });

    let inline_style = use_memo(move || {
        let mut parts = Vec::new();
        if let Some(p) = percentage() {
            parts.push(format!("--progress-value: {p:.2}%"));
        }
        if let Some(b) = buffered_pct() {
            parts.push(format!("--progress-buffered: {b:.2}%"));
        }
        if parts.is_empty() {
            None
        } else {
            Some(parts.join("; "))
        }
    });

    rsx! {
        div {
            role: "progressbar",
            "aria-valuemin": 0,
            "aria-valuemax": props.max,
            "aria-valuenow": props.value.cloned(),
            "data-state": state,
            "data-value": props.value.cloned().map(|v| v.to_string()),
            "data-buffered": props.buffered.cloned().map(|b| b.to_string()),
            "data-max": props.max,
            style: inline_style(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// The props for the [`Indicator`] component.
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Additional attributes to apply to the indicator element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The children of the indicator component.
    #[props(default)]
    pub children: Element,
}

/// Visual indicator representing current progress completion inside [`Root`].
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    rsx! {
        div { "data-progress-indicator": "true", ..props.attributes, {props.children} }
    }
}

/// The props for the [`Buffer`] component.
#[derive(Props, Clone, PartialEq)]
pub struct BufferProps {
    /// Additional attributes to apply to the buffer track element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Secondary buffered track rendered behind [`Indicator`] (uses `--progress-buffered`).
#[component]
pub fn Buffer(props: BufferProps) -> Element {
    rsx! {
        div { "data-progress-buffer": "true", ..props.attributes }
    }
}

/// The props for the [`Circular`] SVG progress ring component.
#[derive(Props, Clone, PartialEq)]
pub struct CircularProps {
    /// Current progress value (`None` renders an indeterminate spinning ring).
    pub value: ReadSignal<Option<f64>>,
    /// Maximum value. Defaults to `100.0`.
    #[props(default = ReadSignal::new(Signal::new(100.0)))]
    pub max: ReadSignal<f64>,
    /// Outer diameter in pixels. Defaults to `48`.
    #[props(default = 48)]
    pub size: u32,
    /// SVG stroke width in pixels. Defaults to `4.0`.
    #[props(default = 4.0)]
    pub stroke_width: f64,
    /// Accessible label for screen readers. Defaults to `"Progress"`.
    #[props(default = "Progress".to_string())]
    pub aria_label: String,
    /// Additional attributes on the circular progress wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional center label/children rendered inside the ring.
    #[props(default)]
    pub children: Option<Element>,
}

/// Headless SVG circular progress ring supporting determinate and indeterminate states.
#[component]
pub fn Circular(props: CircularProps) -> Element {
    let val = (props.value)();
    let raw_max = (props.max)();
    let max_valid = raw_max.is_finite() && raw_max > 0.0;
    let pct = val.map(|v| {
        if !max_valid || !v.is_finite() {
            0.0
        } else {
            ((v / raw_max) * 100.0).clamp(0.0, 100.0)
        }
    });
    let max = if max_valid { raw_max } else { 0.0 };
    let sz = props.size.max(16) as f64;
    let sw = if props.stroke_width.is_finite() {
        props.stroke_width.clamp(1.0, sz / 3.0)
    } else {
        4.0
    };
    let r = (sz - sw) / 2.0;
    let cx = sz / 2.0;
    let circ = 2.0 * std::f64::consts::PI * r;
    let dashoffset = match pct {
        Some(p) => circ * (1.0 - p / 100.0),
        None => circ * 0.72,
    };
    let state = match val {
        Some(v) if max_valid && v >= raw_max => "complete",
        Some(_) => "loading",
        None => "indeterminate",
    };

    rsx! {
        div {
            role: "progressbar",
            aria_label: "{props.aria_label}",
            "aria-valuemin": 0,
            "aria-valuemax": max,
            "aria-valuenow": val,
            "data-progress-circular": "true",
            "data-state": state,
            ..props.attributes,
            svg {
                width: "{props.size}",
                height: "{props.size}",
                view_box: "0 0 {sz} {sz}",
                "aria-hidden": "true",
                circle {
                    cx: "{cx}", cy: "{cx}", r: "{r:.2}",
                    fill: "none", stroke: "currentColor", stroke_opacity: "0.2", stroke_width: "{sw}",
                }
                circle {
                    cx: "{cx}", cy: "{cx}", r: "{r:.2}",
                    fill: "none", stroke: "currentColor", stroke_width: "{sw}", stroke_linecap: "round",
                    stroke_dasharray: "{circ:.2}", stroke_dashoffset: "{dashoffset:.2}",
                    transform: "rotate(-90 {cx} {cx})",
                }
            }
            if let Some(ch) = props.children {
                span { "data-progress-circular-label": "true", {ch} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_root_buffered_and_circular_render_aria() {
        #[component]
        fn App() -> Element {
            rsx! {
                Root {
                    value: Some(45.0),
                    buffered: Some(78.0),
                    Buffer {}
                    Indicator {}
                }
                Circular {
                    value: Some(64.0),
                    size: 56,
                    "64%"
                }
                Circular {
                    value: None,
                    size: 40,
                }
            }
        }
        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains("--progress-value: 45.00%"));
        assert!(html.contains("--progress-buffered: 78.00%"));
        assert!(html.contains(r#"data-progress-buffer="true""#));
        assert!(html.contains(r#"data-progress-circular="true""#));
        assert!(html.contains("64%"));
        assert!(html.contains(r#"data-state="indeterminate""#));
    }
}
