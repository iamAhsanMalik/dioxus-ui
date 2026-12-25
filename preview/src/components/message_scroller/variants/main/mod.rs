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
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 32rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Live Message Stream" }
                    span { class: "text-xs text-foreground-muted",
                        "Auto-pinned log viewport with jump-to-bottom badge"
                    }
                }
                span {
                    class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-xs tabular-nums text-foreground-muted",
                    style: "white-space: nowrap;",
                    if unread() > 0 {
                        "{unread()} unread · {messages().len()} total"
                    } else {
                        "Caught up · {messages().len()} total"
                    }
                }
            }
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
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                span { class: "font-mono text-[11px] text-foreground-subtle", "role=\"log\"" }
                div { style: "display: flex; align-items: center; gap: 0.5rem;",
                    if unread() == 0 {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: move |_| unread.set(2),
                            "Simulate Unread"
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
}
