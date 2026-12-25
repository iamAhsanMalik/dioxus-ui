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
        div { class: "w-full max-w-xl",
            AudioPlayer::Root { tracks }
        }
    }
}
