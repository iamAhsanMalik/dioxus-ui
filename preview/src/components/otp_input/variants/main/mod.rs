use dioxus::prelude::*;
use dioxus_components::OtpInput;

#[component]
pub fn Demo() -> Element {
    let mut code = use_signal(String::new);
    let mut completed = use_signal(String::new);

    let is_complete = completed.read().len() == 6;
    let pill_style = "padding: 0.22rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; cursor: pointer;";

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 26rem; display: flex; flex-direction: column; align-items: center; gap: 1rem; text-align: center;",

            div { style: "width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; text-align: left;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Two-factor verification" }
                    span { class: "text-xs text-foreground-subtle",
                        "Enter or paste the 6-digit code from your authenticator app."
                    }
                }
                span {
                    style: if is_complete {
                        "padding: 0.16rem 0.5rem; border-radius: 9999px; background: #10b981; color: #ffffff; font-size: 0.68rem; font-weight: 600; white-space: nowrap;"
                    } else {
                        "padding: 0.16rem 0.5rem; border-radius: 9999px; border: 1px solid var(--border, #334155); font-size: 0.68rem; font-weight: 500; white-space: nowrap;"
                    },
                    if is_complete { "Verified" } else { "Pending" }
                }
            }

            // Preserves Playwright anchors: [data-otp-root], 6 [data-otp-slot], input[autocomplete="one-time-code"]
            OtpInput::Root {
                length: 6,
                value: code(),
                on_value_change: move |v| code.set(v),
                on_complete: move |v| completed.set(v),
                OtpInput::Group {
                    OtpInput::Slot { index: 0 }
                    OtpInput::Slot { index: 1 }
                    OtpInput::Slot { index: 2 }
                }
                OtpInput::Separator {}
                OtpInput::Group {
                    OtpInput::Slot { index: 3 }
                    OtpInput::Slot { index: 4 }
                    OtpInput::Slot { index: 5 }
                }
            }

            div {
                class: "w-full rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                p {
                    class: "m-0 font-mono text-xs font-medium text-foreground-muted",
                    "data-otp-completed": "{completed()}",
                    "Completed: {completed()}"
                }
                div { style: "display: flex; gap: 0.35rem;",
                    button {
                        r#type: "button",
                        style: pill_style,
                        onclick: move |_| {
                            code.set("482910".to_string());
                            completed.set("482910".to_string());
                        },
                        "Demo Code"
                    }
                    button {
                        r#type: "button",
                        style: pill_style,
                        onclick: move |_| {
                            code.set(String::new());
                            completed.set(String::new());
                        },
                        "Clear"
                    }
                }
            }
        }
    }
}
