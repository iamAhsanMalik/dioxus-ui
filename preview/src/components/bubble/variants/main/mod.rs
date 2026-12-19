use dioxus::prelude::*;
use dioxus_components::bubble::{
    Bubble, BubbleAvatar, BubbleContent, BubbleFooter, BubbleHeader, BubblePlacement, BubbleTyping,
    BubbleVariant,
};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-lg rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Conversation Bubbles" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Start/end alignment, streaming status, and accessible typing indicator."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                    "Streaming"
                }
            }
            div { class: "flex flex-col gap-3",
                Bubble {
                    placement: BubblePlacement::End,
                    variant: BubbleVariant::Filled,
                    BubbleHeader { "You" }
                    BubbleContent { "How fast is dioxus-ui?" }
                    BubbleFooter { "10:41 AM" }
                }
                Bubble {
                    placement: BubblePlacement::Start,
                    variant: BubbleVariant::Outlined,
                    streaming: true,
                    BubbleAvatar { "AI" }
                    BubbleHeader { "Assistant" }
                    BubbleContent { "Zero document::eval overhead with pure Rust signals." }
                    BubbleTyping {}
                }
            }
        }
    }
}
