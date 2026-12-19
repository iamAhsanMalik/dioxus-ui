use dioxus::prelude::*;
use dioxus_components::message::{
    Message, MessageAction, MessageActions, MessageAuthor, MessageContent, MessageHeader,
    MessageRole, MessageStatus, MessageTimestamp,
};

#[component]
pub fn Demo() -> Element {
    let mut last_action = use_signal(|| String::from("None"));

    rsx! {
        div { class: "w-full max-w-lg rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Assistant Message" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Structured chat turn with role metadata, timestamp, and action toolbar."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                    "Sent"
                }
            }
            Message { role: MessageRole::Assistant, status: MessageStatus::Sent,
                MessageHeader {
                    MessageAuthor { "Assistant" }
                    MessageTimestamp { datetime: Some("2026-12-18T10:42:00Z".into()),
                        "10:42 AM"
                    }
                }
                MessageContent { "Dioxus Ui ships composable headless AI and chat primitives." }
                MessageActions {
                    MessageAction {
                        aria_label: "Copy message",
                        onclick: move |_| last_action.set("copied".into()),
                        "Copy"
                    }
                    MessageAction {
                        aria_label: "Retry message",
                        onclick: move |_| last_action.set("retried".into()),
                        "Retry"
                    }
                }
            }
            div { class: "mt-3 flex items-center justify-between border-t border-border pt-2.5 text-xs",
                p {
                    class: "font-mono text-foreground-muted",
                    "data-message-last-action": "{last_action()}",
                    "Action: {last_action()}"
                }
                span { class: "text-[11px] text-foreground-subtle", "Copy or Retry" }
            }
        }
    }
}
