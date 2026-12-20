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

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_AUDIO_ID: AtomicU64 = AtomicU64::new(1);
static SHUFFLE_STATE: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

fn next_audio_id() -> String {
    format!("dx-audio-{}", NEXT_AUDIO_ID.fetch_add(1, Ordering::Relaxed))
}

fn next_shuffle_index(cur: usize, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let mut x = SHUFFLE_STATE.load(Ordering::Relaxed);
    if x == 0 {
        x = 0x9E37_79B9_7F4A_7C15;
    }
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    SHUFFLE_STATE.store(x, Ordering::Relaxed);
    let offset = ((x as usize) % (len - 1)) + 1;
    (cur + offset) % len
}

fn sanitize_secs(val: f64) -> f64 {
    if val.is_finite() {
        val.max(0.0)
    } else {
        0.0
    }
}

fn sanitize_volume(val: f32) -> f32 {
    if val.is_finite() {
        val.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn eval_audio_js(script: &str) {
    if let Ok(func) = js_sys::Function::new_no_args(script).call0(&wasm_bindgen::JsValue::NULL) {
        let _ = func;
    }
}

#[cfg(all(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    any(feature = "desktop", feature = "mobile")
))]
fn eval_audio_js(script: &str) {
    let _ = dioxus_document::eval(script);
}

#[cfg(all(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    not(any(feature = "desktop", feature = "mobile"))
))]
fn eval_audio_js(_script: &str) {}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn read_audio_metric(audio_id: &str, prop: &str) -> Option<f64> {
    let el = web_sys::window()?
        .document()?
        .get_element_by_id(audio_id)?;
    let val = js_sys::Reflect::get(&el, &wasm_bindgen::JsValue::from_str(prop)).ok()?;
    val.as_f64().filter(|v| v.is_finite() && *v >= 0.0)
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn read_audio_metric(_audio_id: &str, _prop: &str) -> Option<f64> {
    None
}

impl AudioPlayerContext {
    /// Return a clone of the currently selected track, if any.
    pub fn current_track(&self) -> Option<AudioTrack> {
        let list = (self.tracks)();
        list.get((self.active_index)()).cloned()
    }

    /// Toggle play/pause.
    pub fn toggle_play(&mut self) {
        if self.tracks.read().is_empty() {
            self.playing.set(false);
            return;
        }
        self.playing.toggle();
    }

    /// Toggle mute state.
    pub fn toggle_mute(&mut self) {
        self.muted.toggle();
    }

    /// Set volume clamped to `0.0..=1.0` and automatically unmute if `> 0`.
    pub fn set_volume(&mut self, vol: f32) {
        if !vol.is_finite() {
            return;
        }
        let clamped = sanitize_volume(vol);
        self.volume.set(clamped);
        if clamped > 0.0 && (self.muted)() {
            self.muted.set(false);
        }
    }

    /// Select a track by index and reset `current_time` to `0.0`.
    pub fn select_track(&mut self, index: usize) {
        let len = (self.tracks)().len();
        if index < len {
            self.active_index.set(index);
            self.current_time.set(0.0);
        }
    }

    /// Advance to the next track (respects `shuffle`, `RepeatMode::One`, and `RepeatMode::All`).
    pub fn next_track(&mut self) {
        let len = (self.tracks)().len();
        if len == 0 {
            return;
        }
        if (self.repeat_mode)() == RepeatMode::One {
            self.current_time.set(0.0);
            return;
        }
        let cur = (self.active_index)();
        let next = if (self.shuffle)() && len > 1 {
            next_shuffle_index(cur, len)
        } else if cur + 1 < len {
            cur + 1
        } else if (self.repeat_mode)() == RepeatMode::All {
            0
        } else {
            cur
        };
        self.active_index.set(next);
        self.current_time.set(0.0);
    }

    /// Go to the previous track (restarts current track when `RepeatMode::One` or past 3 seconds).
    pub fn prev_track(&mut self) {
        let len = (self.tracks)().len();
        if len == 0 {
            return;
        }
        if (self.repeat_mode)() == RepeatMode::One || (self.current_time)() > 3.0 {
            self.current_time.set(0.0);
            return;
        }
        let cur = (self.active_index)();
        let prev = if (self.shuffle)() && len > 1 {
            next_shuffle_index(cur, len)
        } else if cur > 0 {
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

    /// Seek to timestamp in seconds (ignores `NaN`/`Infinity`).
    pub fn seek(&mut self, secs: f64) {
        if !secs.is_finite() {
            return;
        }
        let max_d = self
            .current_track()
            .map(|t| sanitize_secs(t.duration_secs))
            .unwrap_or(0.0);
        self.current_time.set(if max_d > 0.0 {
            secs.clamp(0.0, max_d)
        } else {
            secs.max(0.0)
        });
    }

    /// Formatted `MM:SS / MM:SS` readout for the active track.
    pub fn formatted_time(&self) -> String {
        let dur = self
            .current_track()
            .map(|t| sanitize_secs(t.duration_secs))
            .unwrap_or(0.0);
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
    let audio_id = use_signal(next_audio_id);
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
    let volume = use_signal(|| sanitize_volume(props.default_volume));
    let muted = use_signal(|| false);
    let playback_rate = use_signal(|| 1.0f32);
    let shuffle = use_signal(|| false);
    let repeat_mode = use_signal(|| RepeatMode::Off);
    let eq_preset = use_signal(|| EqPreset::Flat);

    let mut ctx = use_context_provider(|| AudioPlayerContext {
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

    let el_id = audio_id();
    let current_src = ctx.current_track().map(|t| t.src).unwrap_or_default();

    // Sync playing, current_time, volume, muted, and playback_rate to the hidden <audio> element.
    use_effect(move || {
        let id = audio_id();
        let is_playing = (ctx.playing)();
        let vol = sanitize_volume((ctx.volume)());
        let is_muted = (ctx.muted)();
        let rate = {
            let r = (ctx.playback_rate)();
            if r.is_finite() {
                r.clamp(0.25, 4.0)
            } else {
                1.0
            }
        };
        let target_time = sanitize_secs((ctx.current_time)());
        let script = format!(
            "(function(){{const el=document.getElementById({id:?});if(!el)return;\
if(Math.abs((el.volume||0)-{vol})>0.001)el.volume={vol};\
if(el.muted!=={is_muted})el.muted={is_muted};\
if(Math.abs((el.playbackRate||1)-{rate})>0.001)el.playbackRate={rate};\
if(Number.isFinite({target_time})&&Math.abs((el.currentTime||0)-{target_time})>0.75){{try{{el.currentTime={target_time};}}catch(_){{}}}}\
if({is_playing}){{if(el.paused){{const p=el.play();if(p&&p.catch)p.catch(function(){{}});}}}}else{{if(!el.paused)el.pause();}}}})();"
        );
        eval_audio_js(&script);
    });

    let id_for_time = el_id.clone();

    rsx! {
        div {
            role: "region",
            aria_label: props.aria_label,
            "data-slot": "audio-player",
            "data-playing": if (ctx.playing)() { "true" } else { "false" },
            "data-repeat": (ctx.repeat_mode)().as_str(),
            "data-shuffle": if (ctx.shuffle)() { "true" } else { "false" },
            ..props.attributes,
            audio {
                id: "{el_id}",
                src: crate::VideoPlayer::sanitize_media_url(&current_src).unwrap_or_default(),
                hidden: true,
                preload: "metadata",
                "data-slot": "audio-element",
                onplay: move |_| ctx.playing.set(true),
                onpause: move |_| ctx.playing.set(false),
                onended: move |_| {
                    let repeat = (ctx.repeat_mode)();
                    let cur = (ctx.active_index)();
                    let len = (ctx.tracks)().len();
                    if repeat == RepeatMode::One {
                        ctx.seek(0.0);
                    } else if repeat == RepeatMode::Off && !(ctx.shuffle)() && cur + 1 >= len {
                        ctx.playing.set(false);
                        ctx.seek(0.0);
                    } else {
                        ctx.next_track();
                    }
                },
                ontimeupdate: move |_| {
                    if let Some(t) = read_audio_metric(&id_for_time, "currentTime") {
                        ctx.current_time.set(t);
                    }
                },
            }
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

/// Headless mute/unmute trigger.
#[component]
pub fn MuteTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    let muted = (ctx.muted)();
    rsx! {
        button {
            r#type: "button",
            aria_label: if muted { "Unmute" } else { "Mute" },
            aria_pressed: if muted { "true" } else { "false" },
            "data-slot": "audio-mute-trigger",
            "data-muted": if muted { "true" } else { "false" },
            onclick: move |_| ctx.toggle_mute(),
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

/// Props for [`SeekBar`].
#[derive(Props, Clone, PartialEq)]
pub struct SeekBarProps {
    /// Additional HTML attributes applied to the range input.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Headless scrubbable track timeline slider bound to `current_time` and track duration.
#[component]
pub fn SeekBar(props: SeekBarProps) -> Element {
    let mut ctx = use_audio_player();
    let dur = ctx
        .current_track()
        .map(|t| sanitize_secs(t.duration_secs))
        .unwrap_or(0.0)
        .max(1.0);
    let cur = sanitize_secs((ctx.current_time)()).min(dur);

    rsx! {
        input {
            r#type: "range",
            min: "0",
            max: "{dur}",
            step: "0.1",
            value: "{cur}",
            aria_label: "Seek audio",
            "data-slot": "audio-seek-bar",
            oninput: move |evt| {
                if let Ok(v) = evt.value().parse::<f64>() {
                    ctx.seek(v);
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`VolumeSlider`].
#[derive(Props, Clone, PartialEq)]
pub struct VolumeSliderProps {
    /// Additional HTML attributes applied to the range input.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Headless volume range slider (`0..=100`).
#[component]
pub fn VolumeSlider(props: VolumeSliderProps) -> Element {
    let mut ctx = use_audio_player();
    let pct = if (ctx.muted)() {
        0
    } else {
        (sanitize_volume((ctx.volume)()) * 100.0).round() as i32
    };

    rsx! {
        input {
            r#type: "range",
            min: "0",
            max: "100",
            step: "1",
            value: "{pct}",
            aria_label: "Volume",
            "data-slot": "audio-volume-slider",
            oninput: move |evt| {
                if let Ok(v) = evt.value().parse::<f32>() {
                    ctx.set_volume(v / 100.0);
                }
            },
            ..props.attributes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_shuffle_and_sanitize_work() {
        assert_eq!(sanitize_secs(f64::NAN), 0.0);
        assert_eq!(sanitize_secs(-3.0), 0.0);
        assert_eq!(sanitize_volume(f32::INFINITY), 0.0);
        let next = next_shuffle_index(0, 4);
        assert!(next != 0 && next < 4);
    }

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
                    SeekBar {}
                    MuteTrigger { "Mute" }
                    VolumeSlider {}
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
        assert!(html.contains(r#"data-slot="audio-element""#));
        assert!(html.contains(r#"data-slot="audio-seek-bar""#));
        assert!(html.contains(r#"data-slot="audio-volume-slider""#));
        assert!(html.contains(r#"data-slot="audio-mute-trigger""#));
        assert!(html.contains(r#"data-repeat="off""#));
    }
}
