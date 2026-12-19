use dioxus_components::otp_input::{OtpInput, OtpInputGroup, OtpInputSeparator, OtpInputSlot};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut code = use_signal(String::new);
    let mut completed = use_signal(String::new);

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem; align-items: flex-start;",
            OtpInput {
                length: 6,
                value: code(),
                on_value_change: move |v| code.set(v),
                on_complete: move |v| completed.set(v),
                OtpInputGroup {
                    OtpInputSlot { index: 0 }
                    OtpInputSlot { index: 1 }
                    OtpInputSlot { index: 2 }
                }
                OtpInputSeparator {}
                OtpInputGroup {
                    OtpInputSlot { index: 3 }
                    OtpInputSlot { index: 4 }
                    OtpInputSlot { index: 5 }
                }
            }
            p { "data-otp-completed": "{completed()}", "Completed: {completed()}" }
        }
    }
}
