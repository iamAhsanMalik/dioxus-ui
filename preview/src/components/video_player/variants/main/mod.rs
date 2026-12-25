use dioxus::prelude::*;
use dioxus_components::VideoPlayer;
use dioxus_primitives::VideoPlayer::{VideoChapter, VideoQuality};

#[component]
pub fn Demo() -> Element {
    let chapters = vec![
        VideoChapter { title: "Intro".into(), start_secs: 0.0, end_secs: Some(2.0) },
        VideoChapter { title: "Primitives".into(), start_secs: 2.0, end_secs: Some(4.0) },
        VideoChapter { title: "Theming".into(), start_secs: 4.0, end_secs: Some(6.0) },
    ];
    let qualities = vec![
        VideoQuality {
            label: "1080p".into(),
            src: "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4".into(),
        },
        VideoQuality {
            label: "720p".into(),
            src: "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4".into(),
        },
    ];

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-2.5",
            span { class: "text-sm font-medium text-foreground", "Release Walkthrough Player" }
            VideoPlayer::Root {
                src: "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4".to_string(),
                title: Some("Dioxus UI Overview".to_string()),
                default_duration: 6.0,
                chapters,
                qualities,
            }
        }
    }
}
