use dioxus::prelude::*;
use dioxus_components::Message;
use dioxus_components::message::{MessageRole, MessageStatus};

#[component]
pub fn Demo() -> Element {
    let mut last_action = use_signal(|| String::from("None"));

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3",
            Message::Root { role: MessageRole::Assistant, status: MessageStatus::Sent,
                Message::Header {
                    Message::Author { "Assistant" }
                    Message::Timestamp { datetime: Some("2026-12-18T10:42:00Z".into()),
                        "10:42 AM"
                    }
                }
                Message::Content { "Dioxus Ui ships composable headless AI and chat primitives." }
                Message::Actions {
                    Message::Action {
                        aria_label: "Copy message",
                        onclick: move |_| last_action.set("copied".into()),
                        "Copy"
                    }
                    Message::Action {
                        aria_label: "Retry message",
                        onclick: move |_| last_action.set("retried".into()),
                        "Retry"
                    }
                }
            }
            p {
                class: "m-0 h-5 text-center font-mono text-xs text-foreground-muted",
                "data-message-last-action": "{last_action()}",
                "Action: {last_action()}"
            }
        }
    }
}
