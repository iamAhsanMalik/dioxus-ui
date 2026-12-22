use dioxus::prelude::*;
use dioxus_components::video_player::*;
use dioxus_primitives::VideoPlayer::VideoChapter;

#[component]
pub fn Demo() -> Element {
    let chapters = vec![
        VideoChapter { title: "Intro".to_string(), start_secs: 0.0, end_secs: Some(30.0) },
        VideoChapter { title: "Headless Slots".to_string(), start_secs: 30.0, end_secs: Some(95.0) },
        VideoChapter { title: "Zero-JS Publish".to_string(), start_secs: 95.0, end_secs: Some(150.0) },
    ];

    rsx! {
        div { style: "width: 100%; max-width: 32rem;",
            VideoPlayer {
                src: String::new(),
                title: Some("Universal Studio Walkthrough".to_string()),
                default_duration: 150.0,
                variant: VideoPlayerVariant::Compact,
                chapters,
            }
        }
    }
}
