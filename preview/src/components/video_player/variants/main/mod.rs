use dioxus::prelude::*;
use dioxus_components::VideoPlayer;
use dioxus_primitives::VideoPlayer::{VideoChapter, VideoQuality};

#[component]
pub fn Demo() -> Element {
    let chapters = vec![
        VideoChapter {
            title: "Intro".into(),
            start_secs: 0.0,
            end_secs: Some(2.0),
        },
        VideoChapter {
            title: "Primitives".into(),
            start_secs: 2.0,
            end_secs: Some(4.0),
        },
        VideoChapter {
            title: "Theming".into(),
            start_secs: 4.0,
            end_secs: Some(6.0),
        },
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
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 44rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground",
                        "Release Walkthrough Player"
                    }
                    span { class: "text-xs text-foreground-muted",
                        "Chapter markers, quality selector, and keyboard media controls"
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.375rem;",
                    span {
                        class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] text-foreground-muted",
                        style: "white-space: nowrap;",
                        "3 chapters"
                    }
                    span {
                        class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] text-foreground-subtle",
                        style: "white-space: nowrap;",
                        "1080p / 720p"
                    }
                }
            }
            VideoPlayer::Root {
                src: "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4".to_string(),
                title: Some("Dioxus UI Overview".to_string()),
                default_duration: 6.0,
                chapters,
                qualities,
            }
            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "font-mono text-[11px] text-foreground-muted",
                    "0:00 Intro · 0:02 Primitives · 0:04 Theming"
                }
                span { class: "font-mono text-[11px] text-foreground-subtle", "CC0 Media" }
            }
        }
    }
}
