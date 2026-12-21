use dioxus::prelude::*;
use dioxus_components::audio_player::*;
use dioxus_primitives::AudioPlayer::AudioTrack;

#[component]
pub fn Demo() -> Element {
    let tracks = vec![
        AudioTrack {
            id: "1".to_string(),
            title: "Ambient Focus".to_string(),
            artist: "Dioxus Studio".to_string(),
            album: Some("Sessions".to_string()),
            src: String::new(),
            cover: None,
            duration_secs: 184.0,
        },
    ];

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 30rem;",
            AudioPlayer { tracks: tracks.clone(), variant: AudioPlayerVariant::Compact, show_playlist: false, show_eq: false }
            AudioPlayer { tracks, variant: AudioPlayerVariant::MiniBar, show_playlist: false, show_eq: false }
        }
    }
}
