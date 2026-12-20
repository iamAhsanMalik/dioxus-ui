use dioxus::prelude::*;
use dioxus_icons::lucide::{Pause, Play, Repeat, Shuffle, SkipBack, SkipForward, Volume2, VolumeX};
use dioxus_primitives::{
    dioxus_attributes::attributes,
    merge_attributes,
    AudioPlayer::{self as AudioPlayerPrimitive, use_audio_player, AudioTrack, RepeatMode},
    Sound::{play_sound, SoundEvent},
};

pub use dioxus_primitives::AudioPlayer::{AudioPlayerContext, EqPreset};

#[css_module("/src/components/audio_player/style.css")]
pub struct Styles;

/// Layout density variant for [`AudioPlayer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AudioPlayerVariant {
    #[default]
    Full,
    Compact,
    MiniBar,
}

impl AudioPlayerVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Compact => "compact",
            Self::MiniBar => "mini-bar",
        }
    }
}

/// Ready-to-use styled AudioPlayer with playlist, shuffle/repeat, and EQ preset selector.
#[component]
pub fn AudioPlayer(
    tracks: Vec<AudioTrack>,
    #[props(default)] variant: AudioPlayerVariant,
    #[props(default = true)] show_playlist: bool,
    #[props(default = true)] show_eq: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_audio_player,
        "data-variant": variant.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        AudioPlayerPrimitive::Root {
            tracks,
            attributes: merged,
            AudioPlayerBody { variant, show_playlist, show_eq }
        }
    }
}

#[component]
fn AudioPlayerBody(
    variant: AudioPlayerVariant,
    show_playlist: bool,
    show_eq: bool,
) -> Element {
    let mut ctx = use_audio_player();
    let playing = (ctx.playing)();
    let muted = (ctx.muted)();
    let active_idx = (ctx.active_index)();
    let track = ctx.current_track();
    let list = (ctx.tracks)();
    let repeat = (ctx.repeat_mode)();
    let eq = (ctx.eq_preset)();

    rsx! {
        div { class: Styles::dx_audio_now,
            div { class: Styles::dx_audio_meta,
                div { class: Styles::dx_audio_title,
                    {track.as_ref().map(|t| t.title.clone()).unwrap_or_else(|| "No track loaded".to_string())}
                }
                div { class: Styles::dx_audio_artist,
                    {track.as_ref().map(|t| t.artist.clone()).unwrap_or_default()}
                }
            }
            span { class: Styles::dx_audio_time, "{ctx.formatted_time()}" }
        }
        if variant != AudioPlayerVariant::MiniBar {
            AudioPlayerPrimitive::SeekBar { class: Styles::dx_audio_seek }
        }
        div { class: Styles::dx_audio_transport,
            AudioPlayerPrimitive::ShuffleTrigger {
                class: Styles::dx_audio_btn,
                onpointerdown: move |_| play_sound(SoundEvent::Tick),
                Shuffle { size: 15 }
            }
            AudioPlayerPrimitive::PrevTrigger {
                class: Styles::dx_audio_btn,
                onpointerdown: move |_| play_sound(SoundEvent::Tick),
                SkipBack { size: 16 }
            }
            AudioPlayerPrimitive::PlayTrigger {
                class: Styles::dx_audio_play,
                onpointerdown: move |_| {
                    play_sound(if playing { SoundEvent::ToggleOff } else { SoundEvent::ToggleOn });
                },
                if playing { Pause { size: 18 } } else { Play { size: 18 } }
            }
            AudioPlayerPrimitive::NextTrigger {
                class: Styles::dx_audio_btn,
                onpointerdown: move |_| play_sound(SoundEvent::Tick),
                SkipForward { size: 16 }
            }
            AudioPlayerPrimitive::RepeatTrigger {
                class: Styles::dx_audio_btn,
                onpointerdown: move |_| play_sound(SoundEvent::Tick),
                Repeat { size: 15 }
                if repeat == RepeatMode::One {
                    span { class: Styles::dx_audio_repeat_one, "1" }
                }
            }
            AudioPlayerPrimitive::MuteTrigger {
                class: Styles::dx_audio_btn,
                onpointerdown: move |_| play_sound(SoundEvent::Tick),
                if muted { VolumeX { size: 15 } } else { Volume2 { size: 15 } }
            }
            if variant != AudioPlayerVariant::MiniBar {
                AudioPlayerPrimitive::VolumeSlider { class: Styles::dx_audio_vol }
            }
            if show_eq && variant != AudioPlayerVariant::MiniBar {
                span { class: Styles::dx_audio_eq_badge, "EQ: {eq.label()}" }
            }
        }
        if show_playlist && variant == AudioPlayerVariant::Full && list.len() > 1 {
            ul { class: Styles::dx_audio_playlist, "data-slot": "audio-playlist",
                for (idx, item) in list.into_iter().enumerate() {
                    li {
                        button {
                            r#type: "button",
                            class: Styles::dx_audio_track,
                            "data-active": if idx == active_idx { "true" } else { "false" },
                            aria_pressed: if idx == active_idx { "true" } else { "false" },
                            onclick: move |_| {
                                play_sound(SoundEvent::Tick);
                                ctx.select_track(idx);
                            },
                            span { class: Styles::dx_audio_track_title, "{item.title}" }
                            span { class: Styles::dx_audio_track_artist, "{item.artist}" }
                        }
                    }
                }
            }
        }
    }
}
