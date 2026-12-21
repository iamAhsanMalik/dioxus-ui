use dioxus::prelude::*;
use dioxus_primitives::Slider as SliderPrimitive;

#[css_module("/src/components/slider/style.css")]
pub struct Styles;

/// Optional tick mark rendered along a [`Slider`] track (e.g. playback speeds `0.5x`, `1x`, `2x` or EQ dB marks).
#[derive(Clone, PartialEq)]
pub struct SliderMark {
    /// Numeric value along `[min, max]`.
    pub value: f64,
    /// Optional human-readable label below the tick.
    pub label: Option<String>,
}

/// Visibility mode for the value tooltip bubble above the slider thumb.
#[derive(Copy, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum SliderTooltip {
    #[default]
    Never,
    OnHover,
    Always,
}

impl SliderTooltip {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Never => "never",
            Self::OnHover => "hover",
            Self::Always => "always",
        }
    }
}

#[component]
pub fn Slider(
    #[props(default)] value: ReadSignal<Option<f64>>,
    #[props(default = 0.0)] default_value: f64,
    #[props(default = ReadSignal::new(Signal::new(0.0)))] min: ReadSignal<f64>,
    #[props(default = ReadSignal::new(Signal::new(100.0)))] max: ReadSignal<f64>,
    #[props(default = ReadSignal::new(Signal::new(1.0)))] step: ReadSignal<f64>,
    #[props(default = ReadSignal::new(Signal::new(false)))] disabled: ReadSignal<bool>,
    #[props(default = true)] horizontal: bool,
    #[props(default = false)] inverted: bool,
    #[props(default)] on_value_change: Callback<f64>,
    #[props(default)] label: Option<String>,
    /// Optional buffered position (e.g. media stream buffer for video/audio timeline).
    #[props(default)]
    buffered: ReadSignal<Option<f64>>,
    /// Optional labeled tick marks along the track.
    #[props(default)]
    marks: Vec<SliderMark>,
    /// Value tooltip visibility (`Never`, `OnHover`, `Always`).
    #[props(default)]
    tooltip: SliderTooltip,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    #[props(default)] children: Element,
) -> Element {
    let min_v = min();
    let max_v = max();
    let span = (max_v - min_v).abs().max(f64::EPSILON);
    let buf_pct = buffered().map(|b| (((b - min_v) / span) * 100.0).clamp(0.0, 100.0));
    let is_horiz = horizontal;
    let mut live_value = use_signal(|| default_value);
    let current_text = format!("{:.0}", value().unwrap_or(live_value()));

    rsx! {
        SliderPrimitive::Root {
            class: Styles::dx_slider,
            "data-tooltip": tooltip.as_str(),
            value,
            default_value,
            min,
            max,
            step,
            disabled,
            horizontal,
            inverted,
            on_value_change: move |v| {
                live_value.set(v);
                on_value_change.call(v);
            },
            label,
            attributes,
            SliderPrimitive::Track { class: Styles::dx_slider_track,
                if let Some(bp) = buf_pct {
                    div {
                        class: Styles::dx_slider_buffer,
                        style: if is_horiz { format!("width: {bp:.2}%") } else { format!("height: {bp:.2}%") },
                    }
                }
                SliderPrimitive::Indicator { class: Styles::dx_slider_range }
                if !marks.is_empty() {
                    div { class: Styles::dx_slider_marks,
                        for (idx, m) in marks.iter().enumerate() {
                            {
                                let pct = (((m.value - min_v) / span) * 100.0).clamp(0.0, 100.0);
                                let pos_style = if is_horiz {
                                    format!("left: {pct:.2}%")
                                } else {
                                    format!("bottom: {pct:.2}%")
                                };
                                rsx! {
                                    span { key: "mk-{idx}", class: Styles::dx_slider_mark, style: "{pos_style}",
                                        span { class: Styles::dx_slider_mark_tick }
                                        if let Some(lbl) = &m.label {
                                            span { class: Styles::dx_slider_mark_label, "{lbl}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                SliderPrimitive::Thumb { class: Styles::dx_slider_thumb,
                    if tooltip != SliderTooltip::Never {
                        span { class: Styles::dx_slider_tooltip, "{current_text}" }
                    }
                }
            }
            {children}
        }
    }
}

#[component]
pub fn RangeSlider(props: SliderPrimitive::RangeProps) -> Element {
    rsx! {
        SliderPrimitive::Range {
            class: Styles::dx_slider,
            value: props.value,
            default_value: props.default_value,
            min: props.min,
            max: props.max,
            step: props.step,
            disabled: props.disabled,
            horizontal: props.horizontal,
            inverted: props.inverted,
            on_value_change: props.on_value_change,
            label: props.label,
            attributes: props.attributes,
            SliderPrimitive::Track { class: Styles::dx_slider_track,
                SliderPrimitive::Indicator { class: Styles::dx_slider_range }
                SliderPrimitive::Thumb { class: Styles::dx_slider_thumb, index: 0usize }
                SliderPrimitive::Thumb { class: Styles::dx_slider_thumb, index: 1usize }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::badge::{Badge, BadgeSize, BadgeStyle, BadgeVariant};
    use crate::components::button::{
        Button, ButtonGroup, ButtonVariant, SpinnerPosition, SplitButton,
    };
    use crate::components::progress::{CircularProgress, Progress, ProgressSize, ProgressTone};

    #[test]
    fn batch4_button_badge_progress_slider_upgrades_render_via_ssr() {
        #[component]
        fn App() -> Element {
            rsx! {
                ButtonGroup { attached: true,
                    Button { loading: true, loading_text: "Saving...".to_string(), spinner_position: SpinnerPosition::Left, "Save" }
                    SplitButton { variant: ButtonVariant::Primary, "Play" }
                }
                Badge { variant: BadgeVariant::Success, surface: BadgeStyle::Soft, size: BadgeSize::Sm, dot: true, pulse: true, removable: true, "LIVE" }
                Progress { value: Some(42.0), buffered: Some(76.0), tone: ProgressTone::Info, size: ProgressSize::Md, striped: true, show_value: true }
                CircularProgress { value: Some(85.0), tone: ProgressTone::Success }
                Slider {
                    default_value: 35.0,
                    buffered: Some(72.0),
                    tooltip: SliderTooltip::Always,
                    marks: vec![
                        SliderMark { value: 0.0, label: Some("0%".into()) },
                        SliderMark { value: 100.0, label: Some("100%".into()) },
                    ],
                }
            }
        }
        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"aria-busy="true""#));
        assert!(html.contains("Saving..."));
        assert!(html.contains(r#"data-split-button="true""#));
        assert!(html.contains(r#"data-pulse="true""#));
        assert!(html.contains("LIVE"));
        assert!(html.contains("42%"));
        assert!(html.contains("85%"));
        assert!(html.contains("width: 72.00%"));
        assert!(html.contains("100%"));
    }
}
