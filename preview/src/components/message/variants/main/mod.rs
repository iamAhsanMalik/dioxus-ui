use dioxus::prelude::*;
use dioxus_components::message::{MessageRole, MessageStatus};
use dioxus_components::Message;

#[component]
pub fn Demo() -> Element {
    let mut last_action = use_signal(|| String::from("None"));
    let mut status = use_signal(|| MessageStatus::Sent);

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Assistant Message" }
                    span { class: "text-xs text-foreground-muted",
                        "Structured role, timestamp, delivery state, and action bar"
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.25rem;",
                    for (label , next_status) in [
                        ("Sent", MessageStatus::Sent),
                        ("Streaming", MessageStatus::Streaming),
                        ("Error", MessageStatus::Error),
                    ] {
                        button {
                            r#type: "button",
                            class: if status() == next_status { "rounded-md border border-border bg-foreground px-2 py-1 text-xs font-medium text-background" } else { "rounded-md border border-border bg-surface-subtle px-2 py-1 text-xs text-foreground-muted" },
                            style: "cursor: pointer; white-space: nowrap;",
                            onclick: move |_| status.set(next_status),
                            "{label}"
                        }
                    }
                }
            }
            Message::Root { role: MessageRole::Assistant, status: status(),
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
            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                p {
                    class: "m-0 font-mono text-xs text-foreground-muted",
                    "data-message-last-action": "{last_action()}",
                    "Action: {last_action()}"
                }
                span { class: "font-mono text-[11px] text-foreground-subtle", "role: assistant" }
            }
        }
    }
}
