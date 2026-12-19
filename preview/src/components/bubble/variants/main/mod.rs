use dioxus_components::bubble::{
    Bubble, BubbleAvatar, BubbleContent, BubbleFooter, BubbleHeader, BubblePlacement,
    BubbleTyping, BubbleVariant,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem; width: 100%; max-width: 28rem;",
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
