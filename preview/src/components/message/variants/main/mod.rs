use dioxus_components::message::{
    Message, MessageAction, MessageActions, MessageAuthor, MessageContent, MessageHeader,
    MessageRole, MessageStatus, MessageTimestamp,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut last_action = use_signal(|| String::from("None"));

    rsx! {
        div { style: "width: 100%; max-width: 30rem; display: flex; flex-direction: column; gap: 0.5rem;",
            Message {
                role: MessageRole::Assistant,
                status: MessageStatus::Sent,
                MessageHeader {
                    MessageAuthor { "Assistant" }
                    MessageTimestamp { datetime: Some("2026-12-18T10:42:00Z".into()), "10:42 AM" }
                }
                MessageContent { "Batch 4 adds six headless AI and chat primitives." }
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
            p { "data-message-last-action": "{last_action()}", "Action: {last_action()}" }
        }
    }
}
