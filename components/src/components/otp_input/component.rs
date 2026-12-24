use dioxus::prelude::*;
pub use dioxus_primitives::OtpInput::OtpPattern;
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, OtpInput as OtpInputPrimitive,
};

#[css_module("/src/components/otp_input/style.css")]
pub struct Styles;

/// Visual size preset for [`OtpInput()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum OtpInputSize {
    /// Compact slots (`2.25rem`).
    Sm,
    /// Standard slots (`2.75rem`, default — 44px touch compliant!).
    #[default]
    Md,
    /// Large prominent verification slots (`3.25rem`).
    Lg,
}

impl OtpInputSize {
    fn as_str(self) -> &'static str {
        match self {
            OtpInputSize::Sm => "sm",
            OtpInputSize::Md => "md",
            OtpInputSize::Lg => "lg",
        }
    }
}

/// Slot geometry style for [`OtpInput()`].
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum OtpInputVariant {
    /// Individual rounded boxes (default).
    #[default]
    Default,
    /// Merged connected bar with shared borders.
    Connected,
    /// Minimal bottom-underline digits.
    Underline,
    /// Circular/pill PIN slots.
    Pill,
}

impl OtpInputVariant {
    fn as_str(self) -> &'static str {
        match self {
            OtpInputVariant::Default => "default",
            OtpInputVariant::Connected => "connected",
            OtpInputVariant::Underline => "underline",
            OtpInputVariant::Pill => "pill",
        }
    }
}

/// Props for the styled [`OtpInput()`] component.
#[derive(Props, Clone, PartialEq)]
pub struct OtpInputProps {
    /// Number of character slots (default `6`).
    #[props(default = 6)]
    pub length: usize,

    /// Controlled OTP string value.
    #[props(default)]
    pub value: ReadSignal<Option<String>>,

    /// Default value when uncontrolled.
    #[props(default)]
    pub default_value: String,

    /// Fires on every edit, paste, or SMS autofill.
    #[props(default)]
    pub on_value_change: Callback<String>,

    /// Fires once when all slots are filled.
    #[props(default)]
    pub on_complete: Callback<String>,

    /// Input pattern (`Numeric`, `Alphanumeric`, `Alpha`).
    #[props(default)]
    pub pattern: OtpPattern,

    /// Mask entered characters as password dots.
    #[props(default)]
    pub masked: bool,

    /// Disable input editing.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Accessible label for the underlying single `<input>`.
    #[props(default = "One-time passcode".to_string())]
    pub aria_label: String,

    /// Visual size preset (`Sm`, `Md`, `Lg`).
    #[props(default)]
    pub size: OtpInputSize,

    /// Slot geometry variant (`Default`, `Connected`, `Underline`, `Pill`).
    #[props(default)]
    pub variant: OtpInputVariant,

    /// Highlight slots in error state with shake feedback and `aria-invalid="true"`.
    #[props(default)]
    pub invalid: bool,

    /// Highlight slots in verified success state.
    #[props(default)]
    pub success: bool,

    /// Show verifying spinner overlay and temporarily disable edits.
    #[props(default)]
    pub loading: bool,

    /// Optional error message shown beneath the slots.
    #[props(default)]
    pub error_message: Option<String>,

    /// Optional helper hint shown beneath the slots (hidden if `error_message` is set).
    #[props(default)]
    pub helper_text: Option<String>,

    /// Optional form field name submitted with the hidden input.
    #[props(default)]
    pub name: ReadSignal<Option<String>>,

    /// Whether the OTP input is required for native form validation.
    #[props(default)]
    pub required: ReadSignal<bool>,

    /// Whether the OTP input is read-only.
    #[props(default)]
    pub read_only: ReadSignal<bool>,

    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Slot groups & separators.
    pub children: Element,
}

#[component]
pub fn OtpInput(props: OtpInputProps) -> Element {
    let is_disabled = (props.disabled)() || props.loading;
    let base = attributes!(div {
        class: Styles::dx_otp_root,
        "data-size": props.size.as_str(),
        "data-variant": props.variant.as_str(),
        "data-invalid": if props.invalid { "true" } else { "false" },
        "data-success": if props.success { "true" } else { "false" },
        "data-loading": if props.loading { "true" } else { "false" },
        aria_invalid: if props.invalid { Some("true") } else { None },
        aria_busy: if props.loading { Some("true") } else { None },
    });
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div { class: Styles::dx_otp_wrapper,
            div { class: Styles::dx_otp_field_row,
                OtpInputPrimitive::Root {
                    length: props.length,
                    value: props.value,
                    default_value: props.default_value,
                    on_value_change: props.on_value_change,
                    on_complete: props.on_complete,
                    pattern: props.pattern,
                    masked: props.masked,
                    disabled: is_disabled,
                    invalid: props.invalid,
                    aria_label: props.aria_label,
                    name: props.name,
                    required: props.required,
                    read_only: props.read_only,
                    attributes: merged,
                    {props.children}
                }
                if props.loading {
                    span { class: Styles::dx_otp_spinner, role: "status", aria_label: "Verifying code" }
                }
            }
            if let Some(err) = props.error_message {
                p { class: Styles::dx_otp_error, role: "alert", "{err}" }
            } else if let Some(hint) = props.helper_text {
                p { class: Styles::dx_otp_helper, "{hint}" }
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checkbox::{Checkbox, CheckboxSize, CheckboxVariant};
    use crate::number_field::{
        NumberField, NumberFieldDecrement, NumberFieldGroup, NumberFieldIncrement,
        NumberFieldInput, NumberFieldSize, NumberFieldStepperLayout, NumberFieldVariant,
    };
    use crate::radio_group::{RadioGroup, RadioGroupSize, RadioGroupVariant, RadioItem};
    use crate::switch::{Switch, SwitchLabelPosition, SwitchSize, SwitchVariant};
    use crate::textarea::{Textarea, TextareaResize, TextareaSize, TextareaVariant};

    #[test]
    fn batch7_form_controls_render_all_variants_and_states_via_ssr() {
        #[component]
        fn Demo() -> Element {
            rsx! {
                div {
                    Switch {
                        default_checked: true,
                        size: SwitchSize::Lg,
                        variant: SwitchVariant::Success,
                        loading: true,
                        label_on: Some("ON".to_string()),
                        label_off: Some("OFF".to_string()),
                        label: Some("Hardware Decode".to_string()),
                        description: Some("Use GPU acceleration".to_string()),
                        label_position: SwitchLabelPosition::Left,
                    }

                    Checkbox {
                        indeterminate: true,
                        invalid: true,
                        size: CheckboxSize::Lg,
                        variant: CheckboxVariant::Warning,
                        card: true,
                        label: Some("Select All Tracks".to_string()),
                        description: Some("2 of 5 currently selected".to_string()),
                    }

                    RadioGroup {
                        default_value: "pro".to_string(),
                        variant: RadioGroupVariant::Card,
                        size: RadioGroupSize::Lg,
                        RadioItem {
                            value: "pro".to_string(),
                            index: 0usize,
                            description: Some("4K HDR + Spatial Audio".to_string()),
                            badge: Some("Popular".to_string()),
                            "Pro Plan"
                        }
                    }

                    Textarea {
                        variant: TextareaVariant::Outline,
                        size: TextareaSize::Lg,
                        resize: TextareaResize::None,
                        auto_grow: true,
                        invalid: true,
                        max_length: Some(280),
                        current_length: Some(245),
                        show_count: true,
                        clearable: true,
                        footer: Some(rsx! { span { "Markdown enabled" } }),
                        "Hello world"
                    }

                    NumberField {
                        default_value: Some(49.0),
                        min: Some(0.0),
                        max: Some(1000.0),
                        size: NumberFieldSize::Lg,
                        variant: NumberFieldVariant::Filled,
                        stepper_layout: NumberFieldStepperLayout::Split,
                        full_width: true,
                        NumberFieldGroup {
                            prefix: Some("RM".to_string()),
                            suffix: Some(".00".to_string()),
                            NumberFieldDecrement { "-" }
                            NumberFieldInput {}
                            NumberFieldIncrement { "+" }
                        }
                    }

                    OtpInput {
                        length: 6,
                        size: OtpInputSize::Lg,
                        variant: OtpInputVariant::Connected,
                        invalid: true,
                        loading: true,
                        error_message: Some("Invalid verification code".to_string()),
                        OtpInputGroup {
                            OtpInputSlot { index: 0 }
                            OtpInputSlot { index: 1 }
                            OtpInputSlot { index: 2 }
                        }
                        OtpInputSeparator { "-" }
                        OtpInputGroup {
                            OtpInputSlot { index: 3 }
                            OtpInputSlot { index: 4 }
                            OtpInputSlot { index: 5 }
                        }
                    }
                }
            }
        }

        let mut dom = VirtualDom::new(Demo);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("Hardware Decode"));
        assert!(html.contains(r#"data-label-position="left""#));
        assert!(html.contains("Select All Tracks"));
        assert!(html.contains(r#"data-indeterminate="true""#));
        assert!(html.contains(r#"data-variant="card""#));
        assert!(html.contains("Popular"));
        assert!(html.contains(r#"data-auto-grow="true""#));
        assert!(html.contains("245 / 280"));
        assert!(html.contains("Markdown enabled"));
        assert!(html.contains("RM"));
        assert!(html.contains(r#"data-full-width="true""#));
        assert!(html.contains(r#"autocomplete="one-time-code""#));
        assert!(html.contains(r#"data-variant="connected""#));
        assert!(html.contains("Invalid verification code"));
    }
}
