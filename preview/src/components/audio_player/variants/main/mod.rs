use dioxus::prelude::*;
use dioxus_components::AudioPlayer;
use dioxus_primitives::AudioPlayer::AudioTrack;

#[component]
pub fn Demo() -> Element {
    let tracks = vec![
        AudioTrack {
            id: "ep-14".into(),
            title: "Designing Zero-Allocation Virtual Lists".into(),
            artist: "Systems Engineering Weekly".into(),
            album: Some("Season 2".into()),
            src: "https://interactive-examples.mdn.mozilla.net/media/cc0-audio/t-rex-roar.mp3".into(),
            cover: None,
            duration_secs: 184.0,
        },
        AudioTrack {
            id: "ep-15".into(),
            title: "WAI-ARIA Patterns for Keyboard-First UIs".into(),
            artist: "Systems Engineering Weekly".into(),
            album: Some("Season 2".into()),
            src: "https://interactive-examples.mdn.mozilla.net/media/cc0-audio/t-rex-roar.mp3".into(),
            cover: None,
            duration_secs: 242.0,
        },
        AudioTrack {
            id: "ep-16".into(),
            title: "Sub-Millisecond Web Audio Tactile Feedback".into(),
            artist: "Systems Engineering Weekly".into(),
            album: Some("Season 2".into()),
            src: "https://interactive-examples.mdn.mozilla.net/media/cc0-audio/t-rex-roar.mp3".into(),
            cover: None,
            duration_secs: 156.0,
        },
    ];

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 38rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground",
                        "Engineering Podcast Queue"
                    }
                    span { class: "text-xs text-foreground-muted",
                        "Multi-track playlist with timeline scrubbing and queue switching"
                    }
                }
                span {
                    class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] text-foreground-muted",
                    style: "white-space: nowrap;",
                    "Season 2 · 3 episodes"
                }
            }
            AudioPlayer::Root { tracks }
        }
    }
}
