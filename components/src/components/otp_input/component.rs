use dioxus::prelude::*;
use dioxus_primitives::OtpInput as OtpInputPrimitive;
pub use dioxus_primitives::OtpInput::OtpPattern;

#[css_module("/src/components/otp_input/style.css")]
pub struct Styles;

#[component]
pub fn OtpInput(props: OtpInputPrimitive::RootProps) -> Element {
    rsx! {
        OtpInputPrimitive::Root {
            class: Styles::dx_otp_root,
            length: props.length,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            on_complete: props.on_complete,
            pattern: props.pattern,
            masked: props.masked,
            disabled: props.disabled,
            aria_label: props.aria_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn OtpInputGroup(props: OtpInputPrimitive::GroupProps) -> Element {
    rsx! {
        OtpInputPrimitive::Group {
            class: Styles::dx_otp_group,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn OtpInputSlot(props: OtpInputPrimitive::SlotProps) -> Element {
    rsx! {
        OtpInputPrimitive::Slot {
            class: Styles::dx_otp_slot,
            index: props.index,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn OtpInputSeparator(props: OtpInputPrimitive::SeparatorProps) -> Element {
    rsx! {
        OtpInputPrimitive::Separator {
            class: Styles::dx_otp_separator,
            attributes: props.attributes,
            {props.children}
        }
    }
}
