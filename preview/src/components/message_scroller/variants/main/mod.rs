use dioxus_components::message_scroller::{
    MessageScroller, MessageScrollerJumpToBottom, MessageScrollerList, MessageScrollerViewport,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut messages = use_signal(|| {
        (1..=12)
            .map(|i| format!("Message #{i}: Streaming update"))
            .collect::<Vec<_>>()
    });
    let mut unread = use_signal(|| 2usize);

    rsx! {
        div { style: "width: 100%; max-width: 28rem; display: flex; flex-direction: column; gap: 0.5rem;",
            MessageScroller {
                item_count: messages().len(),
                unread_count: unread(),
                on_jump_to_bottom: move |_| unread.set(0),
                MessageScrollerViewport {
                    MessageScrollerList {
                        for msg in messages() {
                            div { style: "padding: 0.5rem; border-radius: 0.5rem; background: var(--primary-color-3);",
                                "{msg}"
                            }
                        }
                    }
                }
                MessageScrollerJumpToBottom {}
            }
            button {
                r#type: "button",
                onclick: move |_| {
                    let next = messages().len() + 1;
                    messages.with_mut(|list| list.push(format!("Message #{next}: New reply")));
                },
                "Add Message"
            }
        }
    }
}
