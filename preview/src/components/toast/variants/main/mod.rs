use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::toast::*;
use dioxus_primitives::Toast::{use_toast, ToastOptions};
use std::time::Duration;

#[component]
pub fn Demo() -> Element {
    rsx! {
        ToastProvider { ToastDemoCard {} }
    }
}

#[component]
fn ToastDemoCard() -> Element {
    let toast_api = use_toast();

    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Notifications" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Trigger stacked, dismissible toast notifications."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                    "Live region"
                }
            }
            div { class: "grid grid-cols-2 gap-2.5",
                Button {
                    r#type: "button",
                    "data-style": "outline",
                    onclick: move |_| {
                        toast_api
                            .info(
                                "Custom Toast".to_string(),
                                ToastOptions::new()
                                    .description("Some info you need")
                                    .duration(Duration::from_secs(60))
                                    .permanent(false),
                            );
                    },
                    "Info (60s)"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| {
                        toast_api
                            .success(
                                "Deployment live".to_string(),
                                ToastOptions::new()
                                    .description("Production build v0.8.2 is now serving traffic.")
                                    .duration(Duration::from_secs(6)),
                            );
                    },
                    "Success"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        toast_api
                            .warning(
                                "Rate limit approaching".to_string(),
                                ToastOptions::new()
                                    .description("85% of your hourly API quota has been used.")
                                    .duration(Duration::from_secs(8)),
                            );
                    },
                    "Warning"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Destructive,
                    onclick: move |_| {
                        toast_api
                            .error(
                                "Build failed".to_string(),
                                ToastOptions::new()
                                    .description("Check the compiler diagnostics in the logs tab.")
                                    .duration(Duration::from_secs(8)),
                            );
                    },
                    "Error"
                }
            }
        }
    }
}
