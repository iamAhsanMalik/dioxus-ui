use dioxus::prelude::*;
use dioxus_icons::lucide::{Maximize2, Minimize2, Pause, PictureInPicture2, Play, Captions, Volume2, VolumeX};
use dioxus_primitives::{
    dioxus_attributes::attributes,
    merge_attributes,
    Sound::{play_sound, SoundEvent},
    VideoPlayer::{
        self as VideoPlayerPrimitive, use_video_player, VideoChapter, VideoQuality, VideoSubtitleTrack,
    },
};

pub use dioxus_primitives::VideoPlayer::{
    format_media_time, VideoPlayerContext,
};

#[css_module("/src/components/video_player/style.css")]
pub struct Styles;

/// Visual framing variant for [`VideoPlayer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VideoPlayerVariant {
    #[default]
    Default,
    Theater,
    Compact,
}

impl VideoPlayerVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Theater => "theater",
            Self::Compact => "compact",
        }
    }
}

/// Ready-to-use styled VideoPlayer built on [`dioxus_primitives::VideoPlayer`].
#[component]
pub fn VideoPlayer(
    src: String,
    #[props(default)] poster: Option<String>,
    #[props(default)] title: Option<String>,
    #[props(default = 0.0)] default_duration: f64,
    #[props(default)] variant: VideoPlayerVariant,
    #[props(default)] subtitles: Vec<VideoSubtitleTrack>,
    #[props(default)] chapters: Vec<VideoChapter>,
    #[props(default)] qualities: Vec<VideoQuality>,
    #[props(default = true)] show_controls: bool,
    #[props(default = true)] keyboard_shortcuts: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_video_player,
        "data-variant": variant.as_str(),
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        VideoPlayerPrimitive::Root {
            src,
            poster,
            default_duration,
            keyboard_shortcuts,
            attributes: merged,
            div { class: Styles::dx_video_stage,
                VideoPlayerPrimitive::Viewport {
                    class: Styles::dx_video_el,
                    subtitles,
                }
                if let Some(t) = title {
                    div { class: Styles::dx_video_title_bar, "{t}" }
                }
            }
            if show_controls {
                VideoControlsBar { chapters, qualities }
            }
        }
    }
}

#[component]
fn VideoControlsBar(
    chapters: Vec<VideoChapter>,
    qualities: Vec<VideoQuality>,
) -> Element {
    let mut ctx = use_video_player();
    let playing = (ctx.playing)();
    let muted = (ctx.muted)();
    let fs = (ctx.fullscreen)();
    let subs = (ctx.subtitles_enabled)();
    let rate = (ctx.playback_rate)();

    rsx! {
        div { class: Styles::dx_video_controls, "data-slot": "video-controls",
            div { class: Styles::dx_video_timeline,
                VideoPlayerPrimitive::SeekBar { class: Styles::dx_video_seek }
                if !chapters.is_empty() {
                    div { class: Styles::dx_video_chapters,
                        for ch in chapters {
                            button {
                                r#type: "button",
                                class: Styles::dx_video_chapter_chip,
                                onclick: move |_| {
                                    play_sound(SoundEvent::Detent);
                                    ctx.seek(ch.start_secs);
                                },
                                "{ch.title}"
                            }
                        }
                    }
                }
            }
            div { class: Styles::dx_video_bar,
                div { class: Styles::dx_video_group,
                    VideoPlayerPrimitive::PlayTrigger {
                        class: Styles::dx_video_btn,
                        onpointerdown: move |_| {
                            play_sound(if playing { SoundEvent::ToggleOff } else { SoundEvent::ToggleOn });
                        },
                        if playing { Pause { size: 16 } } else { Play { size: 16 } }
                    }
                    VideoPlayerPrimitive::MuteTrigger {
                        class: Styles::dx_video_btn,
                        onpointerdown: move |_| play_sound(SoundEvent::Tick),
                        if muted { VolumeX { size: 16 } } else { Volume2 { size: 16 } }
                    }
                    VideoPlayerPrimitive::VolumeSlider { class: Styles::dx_video_vol }
                    VideoPlayerPrimitive::TimeDisplay { class: Styles::dx_video_time }
                }
                div { class: Styles::dx_video_group,
                    if !qualities.is_empty() {
                        {
                            let active_q = (ctx.active_quality)()
                                .unwrap_or_else(|| qualities[0].label.clone());
                            let q_list = qualities.clone();
                            rsx! {
                                select {
                                    class: Styles::dx_video_badge,
                                    aria_label: "Video quality",
                                    "data-slot": "video-quality-select",
                                    value: "{active_q}",
                                    onchange: move |evt| {
                                        let label = evt.value();
                                        if let Some(q) = q_list.iter().find(|item| item.label == label) {
                                            let cur = (ctx.current_time)();
                                            ctx.src.set(q.src.clone());
                                            ctx.active_quality.set(Some(q.label.clone()));
                                            ctx.seek(cur);
                                            play_sound(SoundEvent::Tick);
                                        }
                                    },
                                    for q in qualities {
                                        option {
                                            value: "{q.label}",
                                            selected: q.label == active_q,
                                            "{q.label}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                    VideoPlayerPrimitive::PlaybackRateTrigger {
                        class: Styles::dx_video_btn,
                        onpointerdown: move |_| play_sound(SoundEvent::Tick),
                        "{rate:.2}x"
                    }
                    button {
                        r#type: "button",
                        class: Styles::dx_video_btn,
                        aria_label: "Toggle subtitles",
                        "data-active": if subs { "true" } else { "false" },
                        onclick: move |_| {
                            play_sound(SoundEvent::Tick);
                            ctx.toggle_subtitles();
                        },
                        Captions { size: 16 }
                    }
                    VideoPlayerPrimitive::PipTrigger {
                        class: Styles::dx_video_btn,
                        onpointerdown: move |_| play_sound(SoundEvent::Pop),
                        PictureInPicture2 { size: 16 }
                    }
                    VideoPlayerPrimitive::FullscreenTrigger {
                        class: Styles::dx_video_btn,
                        onpointerdown: move |_| play_sound(SoundEvent::Pop),
                        if fs { Minimize2 { size: 16 } } else { Maximize2 { size: 16 } }
                    }
                }
            }
        }
    }
}
