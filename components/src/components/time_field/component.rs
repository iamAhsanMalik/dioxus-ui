use dioxus::prelude::*;
use dioxus_primitives::TimeField as TimeFieldPrimitive;
pub use dioxus_primitives::TimeField::{TimeSegmentKind, TimeValue};

#[css_module("/src/components/time_field/style.css")]
pub struct Styles;

#[component]
pub fn TimeField(props: TimeFieldPrimitive::RootProps) -> Element {
    rsx! {
        TimeFieldPrimitive::Root {
            class: Styles::dx_time_field,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            hour_cycle_24: props.hour_cycle_24,
            disabled: props.disabled,
            read_only: props.read_only,
            invalid: props.invalid,
            aria_label: props.aria_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn TimeFieldSegment(props: TimeFieldPrimitive::SegmentProps) -> Element {
    rsx! {
        TimeFieldPrimitive::Segment {
            class: Styles::dx_time_segment,
            kind: props.kind,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn TimeFieldSeparator(props: TimeFieldPrimitive::SeparatorProps) -> Element {
    rsx! {
        TimeFieldPrimitive::Separator {
            class: Styles::dx_time_separator,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn TimeFieldPeriod(props: TimeFieldPrimitive::PeriodProps) -> Element {
    rsx! {
        TimeFieldPrimitive::Period {
            class: Styles::dx_time_period,
            attributes: props.attributes,
        }
    }
}
