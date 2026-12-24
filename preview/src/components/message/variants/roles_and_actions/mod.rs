use dioxus::prelude::*;
use dioxus_components::message::{MessageRole, MessageStatus};
use dioxus_components::Message;

#[component]
pub fn Demo() -> Element {
    let mut live_status = use_signal(|| MessageStatus::Streaming);
    let mut last_action = use_signal(|| String::from("None"));
    let mut copied_count = use_signal(|| 0usize);

    let status_busy = matches!(
        live_status(),
        MessageStatus::Sending | MessageStatus::Streaming
    );

    rsx! {
        div { class: "w-full max-w-xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Roles & Actions" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "All MessageRole variants (System, User, Tool, Assistant) and live MessageStatus states."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "{live_status().as_str()}"
                }
            }

            div { class: "mb-3 flex flex-wrap items-center gap-1.5",
                for (label, status) in [
                    ("Streaming", MessageStatus::Streaming),
                    ("Sent", MessageStatus::Sent),
                    ("Sending", MessageStatus::Sending),
                    ("Error", MessageStatus::Error),
                ] {
                    button {
                        key: "{label}",
                        r#type: "button",
                        class: "rounded-md border border-border px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        style: if live_status() == status {
                            "background-color: var(--dx-color-surface-subtle, rgba(128,128,128,0.14)); font-weight: 600;"
                        } else {
                            ""
                        },
                        onclick: move |_| {
                            live_status.set(status);
                            last_action.set(format!("Status -> {}", status.as_str()));
                        },
                        "{label}"
                    }
                }
            }

            div {
                id: "w3-message-thread",
                class: "flex flex-col gap-3",
                Message::Root {
                    role: MessageRole::System,
                    status: MessageStatus::Sent,
                    Message::Header {
                        Message::Author { "System" }
                        Message::Timestamp { datetime: Some("2026-12-25T04:40:00Z".into()),
                            "04:40 AM"
                        }
                    }
                    Message::Content { "Workspace policy: keep all primitives accessible and keyboard-navigable." }
                }

                Message::Root {
                    role: MessageRole::User,
                    status: MessageStatus::Sent,
                    Message::Header {
                        Message::Author { "You" }
                        Message::Timestamp { datetime: Some("2026-12-25T04:41:00Z".into()),
                            "04:41 AM"
                        }
                    }
                    Message::Content { "Run the accessibility check and summarize any issues." }
                    Message::Actions { aria_label: "User message actions".to_string(),
                        Message::Action {
                            onclick: move |_| last_action.set("Edited prompt".into()),
                            "Edit"
                        }
                    }
                }

                Message::Root {
                    role: MessageRole::Tool,
                    status: MessageStatus::Sent,
                    Message::Header {
                        Message::Author { "axe-core runner" }
                        Message::Timestamp { datetime: Some("2026-12-25T04:41:12Z".into()),
                            "04:41 AM"
                        }
                    }
                    Message::Content { "0 violations across 8 landmark and label rules." }
                    Message::Actions { aria_label: "Tool message actions".to_string(),
                        Message::Action {
                            onclick: move |_| last_action.set("Inspected tool output".into()),
                            "Inspect"
                        }
                    }
                }

                Message::Root {
                    id: "w3-message-live",
                    role: MessageRole::Assistant,
                    status: live_status(),
                    Message::Header {
                        Message::Author { "Assistant" }
                        Message::Timestamp { datetime: Some("2026-12-25T04:41:20Z".into()),
                            "04:41 AM"
                        }
                    }
                    Message::Content {
                        match live_status() {
                            MessageStatus::Sending => "Sending response payload...",
                            MessageStatus::Streaming => "Generating accessibility summary with live aria-busy semantics...",
                            MessageStatus::Sent => "All checks passed with zero WCAG 2.2 AA violations.",
                            MessageStatus::Error => "Stream interrupted. Use Retry to request a fresh response.",
                        }
                    }
                    Message::Actions { aria_label: "Assistant message actions".to_string(),
                        Message::Action {
                            disabled: status_busy,
                            onclick: move |_| {
                                copied_count.with_mut(|c| *c += 1);
                                last_action.set(format!("Copied ({})", copied_count()));
                            },
                            "Copy"
                        }
                        Message::Action {
                            disabled: live_status() == MessageStatus::Sending,
                            onclick: move |_| {
                                live_status.set(MessageStatus::Streaming);
                                last_action.set("Retried response".into());
                            },
                            "Retry"
                        }
                    }
                }
            }

            div { class: "mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-border pt-2.5 text-xs",
                p {
                    id: "w3-message-last-action",
                    class: "font-mono text-foreground-muted",
                    "Action: {last_action()}"
                }
                span { class: "text-[11px] text-foreground-subtle", "Copy count: {copied_count()}" }
            }
        }
    }
}
