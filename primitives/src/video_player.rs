//! Headless video player primitive (`VideoPlayer::Root`, `Viewport`, `PlayTrigger`, `MuteTrigger`,
//! `SeekBar`, `VolumeSlider`, `TimeDisplay`, `PlaybackRateTrigger`, `FullscreenTrigger`,
//! `PipTrigger`, `Controls`, `use_video_player`).

use dioxus_core::prelude::*;

/// Format media seconds into `MM:SS` or `H:MM:SS`.
pub fn format_media_time(seconds: f64) -> String {
    if !seconds.is_finite() || seconds <= 0.0 {
        return "00:00".to_string();
    }
    let total = seconds.floor() as u64;
    let hrs = total / 3600;
    let mins = (total % 3600) / 60;
    let secs = total % 60;
    if hrs > 0 {
        format!("{hrs}:{mins:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

/// Chapter marker along the video timeline.
/// Allowlist sanitizer for video/track/poster URLs.
pub fn sanitize_media_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty()
        || trimmed.chars().any(|c| c.is_control())
        || trimmed.starts_with("//")
        || trimmed.starts_with("/\\")
    {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let allowed = lower.starts_with("https://")
        || lower.starts_with("http://")
        || lower.starts_with("blob:")
        || trimmed.starts_with('/')
        || trimmed.starts_with("./")
        || trimmed.starts_with("../");
    allowed.then(|| trimmed.to_string())
}

/// A named chapter marker on the video timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoChapter {
    /// Display title of the chapter.
    pub title: String,
    /// Start timestamp in seconds.
    pub start_secs: f64,
    /// Optional end timestamp in seconds.
    pub end_secs: Option<f64>,
}

/// Subtitle / caption track descriptor (`<track>`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoSubtitleTrack {
    /// Track `.vtt` source URL.
    pub src: String,
    /// Human-readable label (e.g. `"English"`, `"Urdu"`).
    pub label: String,
    /// BCP-47 language code (e.g. `"en"`, `"ur"`).
    pub srclang: String,
    /// Whether this track is enabled by default.
    pub default: bool,
}

/// Selectable quality source (e.g. `"1080p"`, `"720p"`, `"480p"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoQuality {
    /// Display label (e.g. `"1080p HD"`).
    pub label: String,
    /// Media URL for this quality tier.
    pub src: String,
}

/// Reactive video player context returned by [`use_video_player`].
#[derive(Clone, Copy)]
pub struct VideoPlayerContext {
    /// Current media source URL.
    pub src: Signal<String>,
    /// Optional poster image URL.
    pub poster: Signal<Option<String>>,
    /// Whether playback is currently active.
    pub playing: Signal<bool>,
    /// Current playback timestamp in seconds.
    pub current_time: Signal<f64>,
    /// Total media duration in seconds.
    pub duration: Signal<f64>,
    /// Buffered playback position in seconds.
    pub buffered: Signal<f64>,
    /// Audio volume (`0.0..=1.0`).
    pub volume: Signal<f32>,
    /// Whether audio is muted.
    pub muted: Signal<bool>,
    /// Playback speed multiplier (`0.25..=2.0`).
    pub playback_rate: Signal<f32>,
    /// Whether playback loops at end.
    pub loop_media: Signal<bool>,
    /// Whether player is in fullscreen state.
    pub fullscreen: Signal<bool>,
    /// Whether Picture-in-Picture is active.
    pub pip: Signal<bool>,
    /// Whether captions/subtitles are enabled.
    pub subtitles_enabled: Signal<bool>,
    /// Optional active quality label.
    pub active_quality: Signal<Option<String>>,
}

use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_VIDEO_ID: AtomicU64 = AtomicU64::new(1);

fn next_video_id() -> String {
    format!("dx-video-{}", NEXT_VIDEO_ID.fetch_add(1, Ordering::Relaxed))
}

#[derive(Clone, Copy)]
struct VideoDomId(Signal<String>);

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn eval_media_js(script: &str) {
    if let Ok(func) = js_sys::Function::new_no_args(script).call0(&wasm_bindgen::JsValue::NULL) {
        let _ = func;
    }
}

#[cfg(all(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    any(feature = "desktop", feature = "mobile")
))]
fn eval_media_js(script: &str) {
    let _ = dioxus_document::eval(script);
}

#[cfg(all(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    not(any(feature = "desktop", feature = "mobile"))
))]
fn eval_media_js(_script: &str) {}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn is_form_control_focused() -> bool {
    let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.active_element())
    else {
        return false;
    };
    let tag = el.tag_name();
    matches!(
        tag.to_ascii_uppercase().as_str(),
        "INPUT" | "TEXTAREA" | "SELECT"
    )
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn is_form_control_focused() -> bool {
    false
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn read_video_metric(video_id: &str, prop: &str) -> Option<f64> {
    let el = web_sys::window()?
        .document()?
        .get_element_by_id(video_id)?;
    let val = js_sys::Reflect::get(&el, &wasm_bindgen::JsValue::from_str(prop)).ok()?;
    val.as_f64().filter(|v| v.is_finite() && *v >= 0.0)
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn read_video_metric(_video_id: &str, _prop: &str) -> Option<f64> {
    None
}

fn sanitize_duration(val: f64) -> f64 {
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

impl VideoPlayerContext {
    /// Toggle play/pause state.
    pub fn toggle_play(&mut self) {
        self.playing.toggle();
    }

    /// Toggle mute state.
    pub fn toggle_mute(&mut self) {
        self.muted.toggle();
    }

    /// Seek to an absolute timestamp clamped to `0.0..=duration`.
    pub fn seek(&mut self, secs: f64) {
        if !secs.is_finite() {
            return;
        }
        let max_d = sanitize_duration((self.duration)());
        let clamped = if max_d > 0.0 {
            secs.clamp(0.0, max_d)
        } else {
            secs.max(0.0)
        };
        self.current_time.set(clamped);
    }

    /// Seek relative to the current timestamp (e.g. `-5.0` or `+10.0`).
    pub fn seek_by(&mut self, delta: f64) {
        if !delta.is_finite() {
            return;
        }
        let cur = sanitize_duration((self.current_time)());
        self.seek(cur + delta);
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

    /// Cycle through standard playback speeds (`0.5 -> 1.0 -> 1.25 -> 1.5 -> 2.0 -> 0.5`).
    pub fn cycle_playback_rate(&mut self) {
        let cur = (self.playback_rate)();
        let next = if cur < 0.75 {
            1.0
        } else if cur < 1.15 {
            1.25
        } else if cur < 1.4 {
            1.5
        } else if cur < 1.8 {
            2.0
        } else {
            0.5
        };
        self.playback_rate.set(next);
    }

    /// Toggle fullscreen flag.
    pub fn toggle_fullscreen(&mut self) {
        self.fullscreen.toggle();
    }

    /// Toggle Picture-in-Picture flag.
    pub fn toggle_pip(&mut self) {
        self.pip.toggle();
    }

    /// Toggle subtitles flag.
    pub fn toggle_subtitles(&mut self) {
        self.subtitles_enabled.toggle();
    }
}

/// Access the nearest [`Root`]'s reactive [`VideoPlayerContext`].
pub fn use_video_player() -> VideoPlayerContext {
    use_context::<VideoPlayerContext>()
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Primary video source URL.
    pub src: String,
    /// Optional poster image URL.
    #[props(default)]
    pub poster: Option<String>,
    /// Initial playing state (default `false`).
    #[props(default = false)]
    pub default_playing: bool,
    /// Initial duration hint in seconds (useful before metadata loads or for SSR).
    #[props(default = 0.0)]
    pub default_duration: f64,
    /// Initial volume (`0.0..=1.0`, default `0.85`).
    #[props(default = 0.85)]
    pub default_volume: f32,
    /// Initial muted state (default `false`).
    #[props(default = false)]
    pub default_muted: bool,
    /// Initial loop state (default `false`).
    #[props(default = false)]
    pub default_loop: bool,
    /// Enable keyboard shortcuts (Space, M, F, Arrows).
    #[props(default = true)]
    pub keyboard_shortcuts: bool,
    /// Accessible label for the player region.
    #[props(default = "Video player".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes applied to the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Player children (`Viewport`, `Controls`, etc.).
    pub children: Element,
}

/// Root headless video player container providing [`VideoPlayerContext`].
#[component]
pub fn Root(props: RootProps) -> Element {
    let video_id = use_signal(next_video_id);
    let src = use_signal(|| props.src.clone());
    let poster = use_signal(|| props.poster.clone());
    let playing = use_signal(|| props.default_playing);
    let current_time = use_signal(|| 0.0f64);
    let duration = use_signal(|| sanitize_duration(props.default_duration));
    let buffered = use_signal(|| 0.0f64);
    let volume = use_signal(|| sanitize_volume(props.default_volume));
    let muted = use_signal(|| props.default_muted);
    let playback_rate = use_signal(|| 1.0f32);
    let loop_media = use_signal(|| props.default_loop);
    let fullscreen = use_signal(|| false);
    let pip = use_signal(|| false);
    let subtitles_enabled = use_signal(|| false);
    let active_quality = use_signal(|| None::<String>);

    use_context_provider(|| VideoDomId(video_id));
    let mut ctx = use_context_provider(|| VideoPlayerContext {
        src,
        poster,
        playing,
        current_time,
        duration,
        buffered,
        volume,
        muted,
        playback_rate,
        loop_media,
        fullscreen,
        pip,
        subtitles_enabled,
        active_quality,
    });

    let shortcuts = props.keyboard_shortcuts;

    rsx! {
        div {
            role: "region",
            aria_label: props.aria_label,
            tabindex: "0",
            "data-slot": "video-player",
            "data-playing": if (ctx.playing)() { "true" } else { "false" },
            "data-muted": if (ctx.muted)() { "true" } else { "false" },
            "data-fullscreen": if (ctx.fullscreen)() { "true" } else { "false" },
            "data-pip": if (ctx.pip)() { "true" } else { "false" },
            onkeydown: move |evt: KeyboardEvent| {
                if !shortcuts
                    || is_form_control_focused()
                    || evt.modifiers().ctrl()
                    || evt.modifiers().meta()
                    || evt.modifiers().alt()
                {
                    return;
                }
                match evt.key() {
                    Key::Character(ref c) if c == " " || c == "k" || c == "K" => {
                        evt.prevent_default();
                        ctx.toggle_play();
                    }
                    Key::Character(ref c) if c == "j" || c == "J" => {
                        evt.prevent_default();
                        ctx.seek_by(-10.0);
                    }
                    Key::Character(ref c) if c == "l" || c == "L" => {
                        evt.prevent_default();
                        ctx.seek_by(10.0);
                    }
                    Key::Character(ref c) if c == "m" || c == "M" => {
                        evt.prevent_default();
                        ctx.toggle_mute();
                    }
                    Key::Character(ref c) if c == "f" || c == "F" => {
                        evt.prevent_default();
                        ctx.toggle_fullscreen();
                    }
                    Key::Character(ref c) if c == "c" || c == "C" => {
                        evt.prevent_default();
                        ctx.toggle_subtitles();
                    }
                    Key::Named(NamedKey::ArrowRight) => {
                        evt.prevent_default();
                        ctx.seek_by(5.0);
                    }
                    Key::Named(NamedKey::ArrowLeft) => {
                        evt.prevent_default();
                        ctx.seek_by(-5.0);
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        ctx.set_volume((ctx.volume)() + 0.05);
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        ctx.set_volume((ctx.volume)() - 0.05);
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Viewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ViewportProps {
    /// Optional subtitle tracks rendered as `<track>` elements.
    #[props(default)]
    pub subtitles: Vec<VideoSubtitleTrack>,
    /// Whether clicking the video surface toggles play/pause (default `true`).
    #[props(default = true)]
    pub click_to_toggle: bool,
    /// Additional attributes applied to the `<video>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Headless `<video>` media element bound to [`VideoPlayerContext`].
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    let mut ctx = use_video_player();
    let dom_id = use_context::<VideoDomId>().0;
    let video_id = dom_id();
    let click_to_toggle = props.click_to_toggle;

    // Sync playing/volume/muted/playback_rate/current_time/fullscreen to the real <video> element.
    use_effect(move || {
        let id = dom_id();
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
        let target_time = sanitize_duration((ctx.current_time)());
        let fs = (ctx.fullscreen)();
        let script = format!(
            "(function(){{const el=document.getElementById({id:?});if(!el)return;\
if(Math.abs((el.volume||0)-{vol})>0.001)el.volume={vol};\
if(el.muted!=={is_muted})el.muted={is_muted};\
if(Math.abs((el.playbackRate||1)-{rate})>0.001)el.playbackRate={rate};\
if(Number.isFinite({target_time})&&Math.abs((el.currentTime||0)-{target_time})>0.75){{try{{el.currentTime={target_time};}}catch(_){{}}}}\
if({is_playing}){{if(el.paused){{const p=el.play();if(p&&p.catch)p.catch(function(){{}});}}}}else{{if(!el.paused)el.pause();}}\
if({fs}&&document.fullscreenElement!==el&&el.requestFullscreen){{const fp=el.requestFullscreen();if(fp&&fp.catch)fp.catch(function(){{}});}}\
else if(!{fs}&&document.fullscreenElement===el&&document.exitFullscreen){{const ep=document.exitFullscreen();if(ep&&ep.catch)ep.catch(function(){{}});}}}})();"
        );
        eval_media_js(&script);
    });

    let id_for_time = video_id.clone();
    let id_for_meta = video_id.clone();

    rsx! {
        video {
            id: "{video_id}",
            src: sanitize_media_url(&(ctx.src)()).unwrap_or_default(),
            poster: (ctx.poster)(),
            r#loop: (ctx.loop_media)(),
            muted: (ctx.muted)(),
            playsinline: true,
            preload: "metadata",
            "data-slot": "video-viewport",
            onclick: move |_| {
                if click_to_toggle {
                    ctx.toggle_play();
                }
            },
            onplay: move |_| {
                ctx.playing.set(true);
            },
            onpause: move |_| {
                ctx.playing.set(false);
            },
            onended: move |_| {
                if (ctx.loop_media)() {
                    ctx.seek(0.0);
                } else {
                    ctx.playing.set(false);
                }
            },
            ontimeupdate: move |_| {
                if let Some(t) = read_video_metric(&id_for_time, "currentTime") {
                    ctx.current_time.set(t);
                }
            },
            onloadedmetadata: move |_| {
                if let Some(d) = read_video_metric(&id_for_meta, "duration") {
                    ctx.duration.set(d);
                }
            },
            ..props.attributes,
            for track in props.subtitles {
                track {
                    kind: "subtitles",
                    src: sanitize_media_url(&track.src).unwrap_or_default(),
                    srclang: track.srclang,
                    label: track.label,
                    default: track.default,
                }
            }
        }
    }
}

/// Props for headless trigger buttons (`PlayTrigger`, `MuteTrigger`, `PlaybackRateTrigger`,
/// `FullscreenTrigger`, `PipTrigger`).
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes applied to the button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label content.
    pub children: Element,
}

/// Headless play/pause toggle button.
#[component]
pub fn PlayTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_video_player();
    let playing = (ctx.playing)();
    rsx! {
        button {
            r#type: "button",
            aria_label: if playing { "Pause" } else { "Play" },
            aria_pressed: if playing { "true" } else { "false" },
            "data-slot": "video-play-trigger",
            "data-playing": if playing { "true" } else { "false" },
            onclick: move |_| ctx.toggle_play(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless mute/unmute toggle button.
#[component]
pub fn MuteTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_video_player();
    let muted = (ctx.muted)();
    rsx! {
        button {
            r#type: "button",
            aria_label: if muted { "Unmute" } else { "Mute" },
            aria_pressed: if muted { "true" } else { "false" },
            "data-slot": "video-mute-trigger",
            "data-muted": if muted { "true" } else { "false" },
            onclick: move |_| ctx.toggle_mute(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless playback speed cycling trigger (`0.5x`..`2.0x`).
#[component]
pub fn PlaybackRateTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_video_player();
    rsx! {
        button {
            r#type: "button",
            aria_label: "Change playback speed",
            "data-slot": "video-rate-trigger",
            onclick: move |_| ctx.cycle_playback_rate(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless fullscreen toggle button.
#[component]
pub fn FullscreenTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_video_player();
    let fs = (ctx.fullscreen)();
    rsx! {
        button {
            r#type: "button",
            aria_label: if fs { "Exit fullscreen" } else { "Enter fullscreen" },
            aria_pressed: if fs { "true" } else { "false" },
            "data-slot": "video-fullscreen-trigger",
            onclick: move |_| ctx.toggle_fullscreen(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Headless Picture-in-Picture toggle button.
#[component]
pub fn PipTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_video_player();
    let pip = (ctx.pip)();
    rsx! {
        button {
            r#type: "button",
            aria_label: if pip { "Exit Picture-in-Picture" } else { "Enter Picture-in-Picture" },
            aria_pressed: if pip { "true" } else { "false" },
            "data-slot": "video-pip-trigger",
            onclick: move |_| ctx.toggle_pip(),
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

/// Headless scrubbable timeline slider bound to `current_time` and `duration`.
#[component]
pub fn SeekBar(props: SeekBarProps) -> Element {
    let mut ctx = use_video_player();
    let dur = sanitize_duration((ctx.duration)()).max(1.0);
    let cur = sanitize_duration((ctx.current_time)()).min(dur);

    rsx! {
        input {
            r#type: "range",
            min: "0",
            max: "{dur}",
            step: "0.1",
            value: "{cur}",
            aria_label: "Seek video",
            "data-slot": "video-seek-bar",
            onkeydown: move |evt| evt.stop_propagation(),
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
    let mut ctx = use_video_player();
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
            "data-slot": "video-volume-slider",
            onkeydown: move |evt| evt.stop_propagation(),
            oninput: move |evt| {
                if let Ok(v) = evt.value().parse::<f32>() {
                    ctx.set_volume(v / 100.0);
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`TimeDisplay`].
#[derive(Props, Clone, PartialEq)]
pub struct TimeDisplayProps {
    /// Additional HTML attributes applied to the time span.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Headless formatted time readout (`MM:SS / MM:SS`).
#[component]
pub fn TimeDisplay(props: TimeDisplayProps) -> Element {
    let ctx = use_video_player();
    let cur = format_media_time((ctx.current_time)());
    let dur = format_media_time((ctx.duration)());
    rsx! {
        span {
            "data-slot": "video-time-display",
            ..props.attributes,
            "{cur} / {dur}"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_media_time_handles_minutes_hours_and_edge_cases() {
        assert_eq!(format_media_time(0.0), "00:00");
        assert_eq!(format_media_time(-5.0), "00:00");
        assert_eq!(format_media_time(f64::NAN), "00:00");
        assert_eq!(format_media_time(125.0), "02:05");
        assert_eq!(format_media_time(3661.0), "1:01:01");
    }

    #[test]
    fn video_sanitize_helpers_guard_non_finite_values() {
        assert_eq!(sanitize_duration(f64::NAN), 0.0);
        assert_eq!(sanitize_duration(f64::INFINITY), 0.0);
        assert_eq!(sanitize_duration(-12.0), 0.0);
        assert_eq!(sanitize_duration(42.5), 42.5);
        assert_eq!(sanitize_volume(f32::NAN), 0.0);
        assert_eq!(sanitize_volume(1.8), 1.0);
    }

    #[test]
    fn video_player_primitives_render_via_ssr() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Root {
                    src: "https://example.com/demo.mp4".to_string(),
                    default_duration: 185.0,
                    Viewport {}
                    PlayTrigger { "Play" }
                    MuteTrigger { "Mute" }
                    SeekBar {}
                    VolumeSlider {}
                    TimeDisplay {}
                    PlaybackRateTrigger { "1x" }
                    FullscreenTrigger { "FS" }
                    PipTrigger { "PiP" }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-slot="video-player""#));
        assert!(html.contains(r#"data-slot="video-viewport""#));
        assert!(html.contains("id=\"dx-video-"));
        assert!(html.contains("00:00 / 03:05"));
    }
}
