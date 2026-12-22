use dioxus::prelude::*;
use dioxus_components::skeleton::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1.25rem; width: 100%;",
            div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
                span { style: "font-size: 0.76rem; color: var(--secondary-color-5);", "Shimmer Shapes + SkeletonText" }
                div { style: "display: flex; align-items: center; gap: 0.75rem;",
                    Skeleton { variant: SkeletonVariant::Circular, width: Some("40px".to_string()), height: Some("40px".to_string()) }
                    Skeleton { variant: SkeletonVariant::Rounded, width: Some("140px".to_string()), height: Some("18px".to_string()) }
                }
                SkeletonText { lines: 3, animation: SkeletonAnimation::Shimmer }
            }
            div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                span { style: "font-size: 0.76rem; color: var(--secondary-color-5);", "SkeletonCard (Pulse)" }
                SkeletonCard { show_media: true, show_avatar: true, animation: SkeletonAnimation::Pulse }
            }
        }
    }
}
