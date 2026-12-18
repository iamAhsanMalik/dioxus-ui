use dioxus::prelude::*;
pub use dioxus_primitives::Marker::MarkerVariant;
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, Marker as MarkerPrimitive,
};

#[css_module("/src/components/marker/style.css")]
pub struct Styles;

#[component]
pub fn Marker(mut props: MarkerPrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(span {
            class: Styles::dx_marker
        }),
        props.attributes,
    ]);
    MarkerPrimitive::Root(props)
}

#[component]
pub fn MarkerIcon(mut props: MarkerPrimitive::IconProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(span {
            class: Styles::dx_marker_icon
        }),
        props.attributes,
    ]);
    MarkerPrimitive::Icon(props)
}

#[component]
pub fn MarkerLabel(mut props: MarkerPrimitive::LabelProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(span {
            class: Styles::dx_marker_label
        }),
        props.attributes,
    ]);
    MarkerPrimitive::Label(props)
}

#[component]
pub fn MarkerBadge(mut props: MarkerPrimitive::BadgeProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(span {
            class: Styles::dx_marker_badge
        }),
        props.attributes,
    ]);
    MarkerPrimitive::Badge(props)
}
