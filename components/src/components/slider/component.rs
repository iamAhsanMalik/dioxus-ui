use dioxus::prelude::*;
use dioxus_primitives::Slider;

#[css_module("/src/components/slider/style.css")]
pub struct Styles;

#[component]
pub fn Slider(props: Slider::RootProps) -> Element {
    rsx! {
        Slider::Root {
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
            Slider::Track { class: Styles::dx_slider_track,
                Slider::Indicator { class: Styles::dx_slider_range }
                Slider::Thumb { class: Styles::dx_slider_thumb }
            }
        }
    }
}

#[component]
pub fn RangeSlider(props: Slider::RangeProps) -> Element {
    rsx! {
        Slider::Range {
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
            Slider::Track { class: Styles::dx_slider_track,
                Slider::Indicator { class: Styles::dx_slider_range }
                Slider::Thumb { class: Styles::dx_slider_thumb, index: 0usize }
                Slider::Thumb { class: Styles::dx_slider_thumb, index: 1usize }
            }
        }
    }
}
