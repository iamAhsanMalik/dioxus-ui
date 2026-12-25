use dioxus::prelude::*;
use dioxus_components::bubble::{BubblePlacement, BubbleVariant};
use dioxus_components::Bubble;

#[component]
pub fn Demo() -> Element {
    let mut streaming = use_signal(|| true);

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "AI Chat Bubbles" }
                    span { class: "text-xs text-foreground-muted",
                        "Start/end alignment with live streaming and typing status"
                    }
                }
                button {
                    r#type: "button",
                    class: if streaming() { "rounded-md border border-border bg-foreground px-2.5 py-1 text-xs font-medium text-background" } else { "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground-muted" },
                    style: "cursor: pointer; white-space: nowrap;",
                    onclick: move |_| streaming.toggle(),
                    if streaming() {
                        "Streaming: On"
                    } else {
                        "Streaming: Off"
                    }
                }
            }
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-3.5",
                style: "display: flex; flex-direction: column; gap: 0.75rem;",
                Bubble::Root {
                    placement: BubblePlacement::End,
                    variant: BubbleVariant::Filled,
                    Bubble::Header { "You" }
                    Bubble::Content { "How fast is dioxus-ui?" }
                    Bubble::Footer { "10:41 AM" }
                }
                Bubble::Root {
                    placement: BubblePlacement::Start,
                    variant: BubbleVariant::Outlined,
                    streaming: streaming(),
                    Bubble::Avatar { "AI" }
                    Bubble::Header { "Assistant" }
                    Bubble::Content { "Zero document::eval overhead with pure Rust signals." }
                    if streaming() {
                        Bubble::Typing {}
                    }
                }
            }
        }
    }
}
