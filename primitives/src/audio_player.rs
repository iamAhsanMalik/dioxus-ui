//! Headless audio player primitive (`AudioPlayer::Root`, `PlayTrigger`, `PrevTrigger`,
//! `NextTrigger`, `ShuffleTrigger`, `RepeatTrigger`, `SeekBar`, `VolumeSlider`,
//! `use_audio_player`) with multi-track playlist, repeat modes, shuffle, and EQ presets.

use crate::VideoPlayer::format_media_time;
use dioxus_core::prelude::*;

/// Single audio track entry in a playlist.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioTrack {
    /// Unique identifier for the track.
    pub id: String,
    /// Display title.
    pub title: String,
    /// Artist or creator name.
    pub artist: String,
    /// Optional album name.
    pub album: Option<String>,
    /// Audio file or stream URL.
    pub src: String,
    /// Optional cover artwork URL.
    pub cover: Option<String>,
    /// Optional duration hint in seconds.
    pub duration_secs: f64,
}

/// Playlist repeat mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RepeatMode {
    /// Play through playlist once (default).
    #[default]
    Off,
    /// Loop entire playlist.
    All,
    /// Repeat the current track indefinitely.
    One,
}

impl RepeatMode {
    /// Stable string representation (`"off"`, `"all"`, `"one"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::All => "all",
            Self::One => "one",
        }
    }

    /// Cycle `Off -> All -> One -> Off`.
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

/// Equalizer preset label for audio playback UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EqPreset {
    /// Neutral frequency response (default).
    #[default]
    Flat,
    /// Enhanced low frequencies.
    BassBoost,
    /// Clear mid-range voice boost (great for podcasts).
    Vocal,
    /// Warm acoustic balance.
    Acoustic,
    /// Punchy rock contour.
    Rock,
    /// Compressed dynamic range for late-night listening.
    Night,
}

impl EqPreset {
    /// Human-readable preset name.
    pub fn label(self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::BassBoost => "Bass Boost",
            Self::Vocal => "Vocal",
            Self::Acoustic => "Acoustic",
            Self::Rock => "Rock",
            Self::Night => "Night",
        }
    }
}

/// Reactive audio player context returned by [`use_audio_player`].
#[derive(Clone, Copy)]
pub struct AudioPlayerContext {
    /// Playlist tracks.
    pub tracks: Signal<Vec<AudioTrack>>,
    /// Index of the currently active track.
    pub active_index: Signal<usize>,
    /// Whether playback is active.
    pub playing: Signal<bool>,
    /// Current playback timestamp in seconds.
    pub current_time: Signal<f64>,
    /// Volume (`0.0..=1.0`).
    pub volume: Signal<f32>,
    /// Whether audio is muted.
    pub muted: Signal<bool>,
    /// Playback speed (`0.5..=2.0`).
    pub playback_rate: Signal<f32>,
    /// Whether shuffle is active.
    pub shuffle: Signal<bool>,
    /// Current [`RepeatMode`].
    pub repeat_mode: Signal<RepeatMode>,
    /// Current [`EqPreset`].
    pub eq_preset: Signal<EqPreset>,
}

impl AudioPlayerContext {
    /// Return a clone of the currently selected track, if any.
    pub fn current_track(&self) -> Option<AudioTrack> {
        let list = (self.tracks)();
        list.get((self.active_index)()).cloned()
    }

    /// Toggle play/pause.
    pub fn toggle_play(&mut self) {
        self.playing.toggle();
    }

    /// Select a track by index and reset `current_time` to `0.0`.
    pub fn select_track(&mut self, index: usize) {
        let len = (self.tracks)().len();
        if index < len {
            self.active_index.set(index);
            self.current_time.set(0.0);
        }
    }

    /// Advance to the next track (wraps when [`RepeatMode::All`] is active).
    pub fn next_track(&mut self) {
        let len = (self.tracks)().len();
        if len == 0 {
            return;
        }
        let cur = (self.active_index)();
        let next = if cur + 1 < len {
            cur + 1
        } else if (self.repeat_mode)() == RepeatMode::All {
            0
        } else {
            cur
        };
        self.active_index.set(next);
        self.current_time.set(0.0);
    }

    /// Go to the previous track (or restart current track if past 3 seconds).
    pub fn prev_track(&mut self) {
        let len = (self.tracks)().len();
        if len == 0 {
            return;
        }
        if (self.current_time)() > 3.0 {
            self.current_time.set(0.0);
            return;
        }
        let cur = (self.active_index)();
        let prev = if cur > 0 {
            cur - 1
        } else if (self.repeat_mode)() == RepeatMode::All {
            len - 1
        } else {
            0
        };
        self.active_index.set(prev);
        self.current_time.set(0.0);
    }

    /// Cycle [`RepeatMode`].
    pub fn cycle_repeat(&mut self) {
        let next = (self.repeat_mode)().next();
        self.repeat_mode.set(next);
    }

    /// Toggle shuffle mode.
    pub fn toggle_shuffle(&mut self) {
        self.shuffle.toggle();
    }

    /// Seek to timestamp in seconds.
    pub fn seek(&mut self, secs: f64) {
        let max_d = self
            .current_track()
            .map(|t| t.duration_secs)
            .unwrap_or(0.0)
            .max(0.0);
        self.current_time.set(if max_d > 0.0 {
            secs.clamp(0.0, max_d)
        } else {
            secs.max(0.0)
        });
    }

    /// Formatted `MM:SS / MM:SS` readout for the active track.
    pub fn formatted_time(&self) -> String {
        let dur = self.current_track().map(|t| t.duration_secs).unwrap_or(0.0);
        format!(
            "{} / {}",
            format_media_time((self.current_time)()),
            format_media_time(dur)
        )
    }
}

/// Access the nearest [`Root`]'s reactive [`AudioPlayerContext`].
pub fn use_audio_player() -> AudioPlayerContext {
    use_context::<AudioPlayerContext>()
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Initial playlist tracks.
    pub tracks: Vec<AudioTrack>,
    /// Initial track index (default `0`).
    #[props(default = 0)]
    pub default_index: usize,
    /// Initial playing state (default `false`).
    #[props(default = false)]
    pub default_playing: bool,
    /// Initial volume (`0.0..=1.0`, default `0.85`).
    #[props(default = 0.85)]
    pub default_volume: f32,
    /// Accessible label for the audio player region.
    #[props(default = "Audio player".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes applied to the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Player children.
    pub children: Element,
}

/// Root headless audio player container providing [`AudioPlayerContext`].
#[component]
pub fn Root(props: RootProps) -> Element {
    let tracks = use_signal(|| props.tracks.clone());
    let active_index = use_signal(|| {
        if props.tracks.is_empty() {
            0
        } else {
            props.default_index.min(props.tracks.len() - 1)
        }
    });
    let playing = use_signal(|| props.default_playing);
    let current_time = use_signal(|| 0.0f64);
    let volume = use_signal(|| props.default_volume.clamp(0.0, 1.0));
    let muted = use_signal(|| false);
    let playback_rate = use_signal(|| 1.0f32);
    let shuffle = use_signal(|| false);
    let repeat_mode = use_signal(|| RepeatMode::Off);
    let eq_preset = use_signal(|| EqPreset::Flat);

    let ctx = use_context_provider(|| AudioPlayerContext {
        tracks,
        active_index,
        playing,
        current_time,
        volume,
        muted,
        playback_rate,
        shuffle,
        repeat_mode,
        eq_preset,
    });

    rsx! {
        div {
            role: "region",
            aria_label: props.aria_label,
            "data-slot": "audio-player",
            "data-playing": if (ctx.playing)() { "true" } else { "false" },
            "data-repeat": (ctx.repeat_mode)().as_str(),
            "data-shuffle": if (ctx.shuffle)() { "true" } else { "false" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for headless audio trigger buttons.
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button children.
    pub children: Element,
}

/// Headless play/pause trigger.
#[component]
pub fn PlayTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    let playing = (ctx.playing)();
    rsx! {
        button {
            r#type: "button",
            aria_label: if playing { "Pause" } else { "Play" },
            aria_pressed: if playing { "true" } else { "false" },
            "data-slot": "audio-play-trigger",
            onclick: move |_| ctx.toggle_play(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless previous track trigger.
#[component]
pub fn PrevTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    rsx! {
        button {
            r#type: "button",
            aria_label: "Previous track",
            "data-slot": "audio-prev-trigger",
            onclick: move |_| ctx.prev_track(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless next track trigger.
#[component]
pub fn NextTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    rsx! {
        button {
            r#type: "button",
            aria_label: "Next track",
            "data-slot": "audio-next-trigger",
            onclick: move |_| ctx.next_track(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless shuffle toggle trigger.
#[component]
pub fn ShuffleTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    let on = (ctx.shuffle)();
    rsx! {
        button {
            r#type: "button",
            aria_label: "Toggle shuffle",
            aria_pressed: if on { "true" } else { "false" },
            "data-slot": "audio-shuffle-trigger",
            "data-active": if on { "true" } else { "false" },
            onclick: move |_| ctx.toggle_shuffle(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless repeat mode cycling trigger (`Off -> All -> One`).
#[component]
pub fn RepeatTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    let mode = (ctx.repeat_mode)();
    rsx! {
        button {
            r#type: "button",
            aria_label: "Cycle repeat mode",
            "data-slot": "audio-repeat-trigger",
            "data-repeat": mode.as_str(),
            onclick: move |_| ctx.cycle_repeat(),
            ..props.attributes,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_player_primitives_render_via_ssr() {
        let mut dom = VirtualDom::new(|| {
            let tracks = vec![AudioTrack {
                id: "1".into(),
                title: "Midnight Rust".into(),
                artist: "Selfima Studio".into(),
                album: Some("Dioxus Sessions".into()),
                src: "https://example.com/track1.mp3".into(),
                cover: None,
                duration_secs: 214.0,
            }];
            rsx! {
                Root {
                    tracks,
                    PrevTrigger { "Prev" }
                    PlayTrigger { "Play" }
                    NextTrigger { "Next" }
                    ShuffleTrigger { "Shuffle" }
                    RepeatTrigger { "Repeat" }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-slot="audio-player""#));
        assert!(html.contains(r#"data-repeat="off""#));
    }
}
