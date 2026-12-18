use dioxus::prelude::*;
use dioxus_primitives::NumberField as NumberFieldPrimitive;

#[css_module("/src/components/number_field/style.css")]
pub struct Styles;

#[component]
pub fn NumberField(props: NumberFieldPrimitive::RootProps) -> Element {
    rsx! {
        NumberFieldPrimitive::Root {
            class: Styles::dx_number_field,
            id: props.id,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            min: props.min,
            max: props.max,
            step: props.step,
            large_step: props.large_step,
            disabled: props.disabled,
            read_only: props.read_only,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn NumberFieldGroup(props: NumberFieldPrimitive::GroupProps) -> Element {
    rsx! {
        NumberFieldPrimitive::Group {
            class: Styles::dx_number_field_group,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn NumberFieldInput(props: NumberFieldPrimitive::InputProps) -> Element {
    rsx! {
        NumberFieldPrimitive::Input {
            class: Styles::dx_number_field_input,
            placeholder: props.placeholder,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn NumberFieldDecrement(props: NumberFieldPrimitive::DecrementProps) -> Element {
    rsx! {
        NumberFieldPrimitive::Decrement {
            class: Styles::dx_number_field_button,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn NumberFieldIncrement(props: NumberFieldPrimitive::IncrementProps) -> Element {
    rsx! {
        NumberFieldPrimitive::Increment {
            class: Styles::dx_number_field_button,
            attributes: props.attributes,
            {props.children}
        }
    }
}
