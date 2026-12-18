use dioxus::prelude::*;
use dioxus_primitives::Field as FieldPrimitive;

#[css_module("/src/components/field/style.css")]
pub struct Styles;

#[component]
pub fn Field(props: FieldPrimitive::RootProps) -> Element {
    rsx! {
        FieldPrimitive::Root {
            class: Styles::dx_field,
            id: props.id,
            name: props.name,
            disabled: props.disabled,
            invalid: props.invalid,
            required: props.required,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn FieldLabel(props: FieldPrimitive::LabelProps) -> Element {
    rsx! {
        FieldPrimitive::Label {
            class: Styles::dx_field_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn FieldControl(props: FieldPrimitive::ControlProps) -> Element {
    rsx! {
        FieldPrimitive::Control {
            class: Styles::dx_field_control,
            value: props.value,
            default_value: props.default_value,
            r#type: props.r#type,
            placeholder: props.placeholder,
            on_value_change: props.on_value_change,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn FieldDescription(props: FieldPrimitive::DescriptionProps) -> Element {
    rsx! {
        FieldPrimitive::Description {
            class: Styles::dx_field_description,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn FieldError(props: FieldPrimitive::ErrorProps) -> Element {
    rsx! {
        FieldPrimitive::Error {
            class: Styles::dx_field_error,
            force_show: props.force_show,
            attributes: props.attributes,
            {props.children}
        }
    }
}
