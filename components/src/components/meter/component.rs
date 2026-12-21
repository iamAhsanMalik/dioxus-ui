use dioxus::prelude::*;
use dioxus_primitives::Meter as MeterPrimitive;

#[css_module("/src/components/meter/style.css")]
pub struct Styles;

#[component]
pub fn Meter(props: MeterPrimitive::RootProps) -> Element {
    rsx! {
        MeterPrimitive::Root {
            class: Styles::dx_meter,
            value: props.value,
            min: props.min,
            max: props.max,
            low: props.low,
            high: props.high,
            optimum: props.optimum,
            aria_valuetext: props.aria_valuetext,
            label_id: props.label_id,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn MeterLabel(props: MeterPrimitive::LabelProps) -> Element {
    rsx! {
        MeterPrimitive::Label {
            class: Styles::dx_meter_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn MeterValue(props: MeterPrimitive::ValueProps) -> Element {
    rsx! {
        MeterPrimitive::Value {
            class: Styles::dx_meter_value,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn MeterTrack(props: MeterPrimitive::TrackProps) -> Element {
    rsx! {
        MeterPrimitive::Track {
            class: Styles::dx_meter_track,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn MeterIndicator(props: MeterPrimitive::IndicatorProps) -> Element {
    rsx! {
        MeterPrimitive::Indicator {
            class: Styles::dx_meter_indicator,
            attributes: props.attributes,
        }
    }
}
