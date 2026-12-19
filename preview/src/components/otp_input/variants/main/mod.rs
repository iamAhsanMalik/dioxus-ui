use dioxus::prelude::*;
use dioxus_components::otp_input::{OtpInput, OtpInputGroup, OtpInputSeparator, OtpInputSlot};

#[component]
pub fn Demo() -> Element {
    let mut code = use_signal(String::new);
    let mut completed = use_signal(String::new);

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-1",
                span { class: "text-sm font-semibold text-foreground", "Two-factor verification" }
                span { class: "text-xs text-foreground-subtle",
                    "Enter or paste the 6-digit code from your authenticator app."
                }
            }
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
            p {
                class: "m-0 rounded-lg border border-border bg-surface px-3 py-1.5 text-xs font-medium text-foreground-muted",
                "data-otp-completed": "{completed()}",
                "Completed: {completed()}"
            }
        }
    }
}
