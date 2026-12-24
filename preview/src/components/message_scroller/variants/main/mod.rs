use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::MessageScroller;

#[component]
pub fn Demo() -> Element {
    let mut messages = use_signal(|| {
        (1..=12)
            .map(|i| format!("Message #{i}: Streaming update"))
            .collect::<Vec<_>>()
    });
    let mut unread = use_signal(|| 2usize);

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3",
            MessageScroller::Root {
                item_count: messages().len(),
                unread_count: unread(),
                on_jump_to_bottom: move |_| unread.set(0),
                MessageScroller::Viewport {
                    MessageScroller::List {
                        for msg in messages() {
                            div { class: "rounded-lg border border-border bg-surface-subtle px-3 py-2 text-xs text-foreground",
                                "{msg}"
                            }
                        }
                    }
                }
                MessageScroller::JumpToBottom {}
            }
            div { class: "flex items-center justify-between gap-3",
                span { class: "font-mono text-xs tabular-nums text-foreground-muted",
                    if unread() > 0 {
                        "{unread()} unread · {messages().len()} total"
                    } else {
                        "Caught up · {messages().len()} total"
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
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
