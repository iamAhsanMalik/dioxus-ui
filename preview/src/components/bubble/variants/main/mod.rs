use dioxus::prelude::*;
use dioxus_components::Bubble;
use dioxus_components::bubble::{BubblePlacement, BubbleVariant};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3",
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
                streaming: true,
                Bubble::Avatar { "AI" }
                Bubble::Header { "Assistant" }
                Bubble::Content { "Zero document::eval overhead with pure Rust signals." }
                Bubble::Typing {}
            }
        }
    }
}
