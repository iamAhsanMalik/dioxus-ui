use dioxus::prelude::*;
use dioxus_components::bubble::{
    Bubble, BubbleAvatar, BubbleContent, BubbleFooter, BubbleHeader, BubblePlacement, BubbleTyping,
    BubbleVariant,
};

#[derive(Clone, PartialEq)]
struct ChatMsg {
    id: usize,
    sender: &'static str,
    avatar: &'static str,
    placement: BubblePlacement,
    body: String,
    meta: &'static str,
}

const BTN_STYLE: &str = "padding: 0.25rem 0.65rem; border-radius: 0.375rem; border: 1px solid #cbd5e1; background: #ffffff; color: #0f172a; font-size: 0.72rem; font-weight: 500; cursor: pointer;";
const BTN_ACTIVE_STYLE: &str = "padding: 0.25rem 0.65rem; border-radius: 0.375rem; border: 1px solid #0f172a; background: #0f172a; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer;";

#[component]
pub fn Demo() -> Element {
    let mut variant = use_signal(|| BubbleVariant::Outlined);
    let mut streaming = use_signal(|| true);
    let mut draft = use_signal(String::new);
    let mut messages = use_signal(|| {
        vec![
            ChatMsg {
                id: 1,
                sender: "You",
                avatar: "AM",
                placement: BubblePlacement::End,
                body: "Summarize the QR code updates in Wave 1.".to_string(),
                meta: "10:40 AM · Sent",
            },
            ChatMsg {
                id: 2,
                sender: "Assistant",
                avatar: "AI",
                placement: BubblePlacement::Start,
                body: "QrCode now ships 9 composable sub-components, QrPayload helpers (wifi, vcard, mailto, totp, payment), and 5 QrStatus states including Locked.".to_string(),
                meta: "10:40 AM · 42 tokens",
            },
        ]
    });

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 40rem; padding: 1.25rem; border-radius: 0.75rem; border: 1px solid #e2e8f0; background: #f8fafc;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-wrap: wrap; gap: 0.3rem; align-items: center;",
                    span { style: "font-size: 0.72rem; font-weight: 600; color: #475569;", "Variant:" }
                    for (lbl, v) in [
                        ("Filled", BubbleVariant::Filled),
                        ("Outlined", BubbleVariant::Outlined),
                        ("Shadow", BubbleVariant::Shadow),
                        ("Borderless", BubbleVariant::Borderless),
                    ] {
                        button {
                            r#type: "button",
                            style: if variant() == v { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                            onclick: move |_| variant.set(v),
                            "{lbl}"
                        }
                    }
                }
                button {
                    r#type: "button",
                    style: if streaming() { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                    onclick: move |_| streaming.toggle(),
                    if streaming() { "Streaming: On" } else { "Streaming: Off" }
                }
            }

            div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
                for msg in messages() {
                    Bubble {
                        key: "msg-{msg.id}",
                        placement: msg.placement,
                        variant: if msg.placement == BubblePlacement::End {
                            BubbleVariant::Filled
                        } else {
                            variant()
                        },
                        BubbleAvatar { "{msg.avatar}" }
                        BubbleHeader { "{msg.sender}" }
                        BubbleContent { "{msg.body}" }
                        BubbleFooter { "{msg.meta}" }
                    }
                }

                if streaming() {
                    Bubble {
                        placement: BubblePlacement::Start,
                        variant: variant(),
                        streaming: true,
                        BubbleAvatar { "AI" }
                        BubbleHeader { "Assistant · Streaming" }
                        BubbleContent {
                            "Drafting example payload comparisons for Wi-Fi and payment QR codes…"
                        }
                        BubbleTyping { label: "Assistant is generating a response".to_string() }
                    }
                }
            }

            form {
                style: "display: flex; gap: 0.5rem; margin-top: 0.25rem;",
                onsubmit: move |evt: FormEvent| {
                    evt.prevent_default();
                    let text = draft().trim().to_string();
                    if text.is_empty() {
                        return;
                    }
                    let next_id = messages().len() + 1;
                    messages.with_mut(|list| {
                        list.push(ChatMsg {
                            id: next_id,
                            sender: "You",
                            avatar: "AM",
                            placement: BubblePlacement::End,
                            body: text,
                            meta: "Just now",
                        });
                    });
                    draft.set(String::new());
                    streaming.set(true);
                },
                input {
                    r#type: "text",
                    placeholder: "Send a follow-up message...",
                    value: "{draft}",
                    oninput: move |evt| draft.set(evt.value()),
                    style: "flex: 1; padding: 0.45rem 0.75rem; border-radius: 0.5rem; border: 1px solid #cbd5e1; background: #ffffff; color: #0f172a; font-size: 0.8rem;",
                    aria_label: "Message composer",
                }
                button {
                    r#type: "submit",
                    style: BTN_ACTIVE_STYLE,
                    "Send"
                }
            }
        }
    }
}
