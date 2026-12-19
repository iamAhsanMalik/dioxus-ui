use dioxus::prelude::*;
use dioxus_components::message_scroller::{
    MessageScroller, MessageScrollerJumpToBottom, MessageScrollerList, MessageScrollerViewport,
};

#[component]
pub fn Demo() -> Element {
    let mut messages = use_signal(|| {
        (1..=12)
            .map(|i| format!("Message #{i}: Streaming update"))
            .collect::<Vec<_>>()
    });
    let mut unread = use_signal(|| 2usize);

    rsx! {
        div { class: "w-full max-w-lg rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-3 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Live Stream Viewport" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Auto-scrolling message log with unread jump-to-bottom pill."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] font-medium text-foreground-muted",
                    "{messages().len()} msgs"
                }
            }
            MessageScroller {
                item_count: messages().len(),
                unread_count: unread(),
                on_jump_to_bottom: move |_| unread.set(0),
                MessageScrollerViewport {
                    MessageScrollerList {
                        for msg in messages() {
                            div { class: "rounded-lg border border-border bg-surface-subtle px-3 py-2 text-xs text-foreground",
                                "{msg}"
                            }
                        }
                    }
                }
                MessageScrollerJumpToBottom {}
            }
            div { class: "mt-3 flex items-center justify-between border-t border-border pt-3",
                span { class: "text-xs text-foreground-muted",
                    if unread() > 0 {
                        "{unread()} unread below"
                    } else {
                        "Caught up"
                    }
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface-subtle px-3 py-1.5 text-xs font-medium text-foreground transition-colors hover:bg-surface-hover",
                    onclick: move |_| {
                        let next = messages().len() + 1;
                        messages.with_mut(|list| list.push(format!("Message #{next}: New reply")));
                    },
                    "Add Message"
                }
            }
        }
    }
}
