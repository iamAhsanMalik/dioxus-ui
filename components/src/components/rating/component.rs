use dioxus::prelude::*;
use dioxus_primitives::Rating as RatingPrimitive;

#[css_module("/src/components/rating/style.css")]
pub struct Styles;

#[component]
pub fn Rating(props: RatingPrimitive::RootProps) -> Element {
    rsx! {
        RatingPrimitive::Root {
            class: Styles::dx_rating,
            max: props.max,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            step: props.step,
            read_only: props.read_only,
            disabled: props.disabled,
            aria_label: props.aria_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn RatingItem(props: RatingPrimitive::ItemProps) -> Element {
    rsx! {
        RatingPrimitive::Item {
            class: Styles::dx_rating_item,
            value: props.value,
            attributes: props.attributes,
            children: props.children,
        }
    }
}
