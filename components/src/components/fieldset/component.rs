use dioxus::prelude::*;
use dioxus_primitives::Fieldset as FieldsetPrimitive;

#[css_module("/src/components/fieldset/style.css")]
pub struct Styles;

#[component]
pub fn Fieldset(props: FieldsetPrimitive::RootProps) -> Element {
    rsx! {
        FieldsetPrimitive::Root {
            class: Styles::dx_fieldset,
            legend_id: props.legend_id,
            disabled: props.disabled,
            invalid: props.invalid,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn FieldsetLegend(props: FieldsetPrimitive::LegendProps) -> Element {
    rsx! {
        FieldsetPrimitive::Legend {
            class: Styles::dx_fieldset_legend,
            attributes: props.attributes,
            {props.children}
        }
    }
}
