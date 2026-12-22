use dioxus::prelude::*;
use dioxus_components::otp_input::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.15rem; align-items: flex-start;",
            OtpInput {
                length: 6,
                variant: OtpInputVariant::Connected,
                size: OtpInputSize::Sm,
                default_value: "482910".to_string(),
                success: true,
                helper_text: Some("Connected variant · Verified".to_string()),
                OtpInputGroup {
                    for i in 0..6 {
                        OtpInputSlot { index: i }
                    }
                }
            }
            OtpInput {
                length: 4,
                variant: OtpInputVariant::Underline,
                masked: true,
                default_value: "1234".to_string(),
                helper_text: Some("Underline + masked PIN".to_string()),
                OtpInputGroup {
                    for i in 0..4 {
                        OtpInputSlot { index: i }
                    }
                }
            }
            OtpInput {
                length: 4,
                variant: OtpInputVariant::Pill,
                invalid: true,
                error_message: Some("Invalid verification code".to_string()),
                OtpInputGroup {
                    for i in 0..4 {
                        OtpInputSlot { index: i }
                    }
                }
            }
        }
    }
}
