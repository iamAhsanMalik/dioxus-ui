//! Headless tactile UI sound primitive (`Sound::Provider`, `Sound::Toggle`, `Sound::Region`,
//! `use_sound`, `try_use_sound`, `play_sound`) powered by a zero-asset procedural Web Audio API
//! synthesizer (0 KB audio assets, works across Web WASM, Desktop WebView, and Mobile WebView).
//!
//! Follows Apple HIG and Material Design sound guidelines:
//! - Opt-in by default (`default_enabled: false`) so apps remain silent unless enabled.
//! - Subtle master gain (`volume * 0.14`) that never overpowers music/media playback.
//! - Respects `prefers-reduced-motion: reduce` by default (`respect_reduced_motion: true`).
//! - Built-in rate-limiting for high-frequency `Detent` ticks (sliders/carousels).

use crate::use_controlled;
use dioxus_core::prelude::*;

/// Semantic tactile sound events mapped to UI interactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundEvent {
    /// Crisp 15ms mechanical click for buttons, tabs, checkboxes, radios, and menu items.
    Tick,
    /// Rising 30ms tone for switches turning ON and accordions/cards expanding.
    ToggleOn,
    /// Falling 30ms tone for switches turning OFF and accordions/cards collapsing.
    ToggleOff,
    /// Soft 42ms sine pop for dialogs, popovers, drawers, and command palettes opening.
    Pop,
    /// Ultra-quiet 8ms micro-detent for stepped sliders and carousel snaps (rate-limited).
    Detent,
    /// Gentle two-note harmonic chime (`C6 -> E6`) for confirmations, pings, and success toasts.
    Success,
    /// Low muted double-thud for validation errors and failed actions.
    Error,
    /// Explicit silence — suppresses sound for a specific component or handler.
    Silent,
}

impl SoundEvent {
    /// Stable string identifier passed to the procedural Web Audio synthesizer.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tick => "tick",
            Self::ToggleOn => "toggleOn",
            Self::ToggleOff => "toggleOff",
            Self::Pop => "pop",
            Self::Detent => "detent",
            Self::Success => "success",
            Self::Error => "error",
            Self::Silent => "silent",
        }
    }
}

/// Oscillator waveform used by [`SoundTuner`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SoundWaveform {
    /// Smooth, warm sine wave.
    Sine,
    /// Balanced tactile triangle wave (default).
    #[default]
    Triangle,
    /// Retro square wave.
    Square,
    /// Bright sawtooth wave.
    Sawtooth,
}

impl SoundWaveform {
    /// Returns the Web Audio `OscillatorType` string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sine => "sine",
            Self::Triangle => "triangle",
            Self::Square => "square",
            Self::Sawtooth => "sawtooth",
        }
    }
}

/// Fine-grained synthesis parameters for [`SoundProfile::Custom`] or one-off playback.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundTuner {
    /// Pitch multiplier (`0.5..=2.0`, default `1.0`).
    pub pitch_mult: f32,
    /// Filtered noise transient multiplier (`0.0..=1.5`, default `1.0`).
    pub noise_mult: f32,
    /// Decay duration multiplier (`0.5..=2.0`, default `1.0`).
    pub decay_mult: f32,
    /// Primary oscillator waveform.
    pub waveform: SoundWaveform,
}

impl Default for SoundTuner {
    fn default() -> Self {
        Self {
            pitch_mult: 1.0,
            noise_mult: 1.0,
            decay_mult: 1.0,
            waveform: SoundWaveform::Triangle,
        }
    }
}

impl SoundTuner {
    /// Clamp synthesis parameters to finite, Web Audio-safe ranges so `NaN`/`Inf`
    /// or non-positive values never break oscillator/gain ramps.
    pub fn sanitized(self) -> Self {
        Self {
            pitch_mult: if self.pitch_mult.is_finite() {
                self.pitch_mult.clamp(0.25, 4.0)
            } else {
                1.0
            },
            noise_mult: if self.noise_mult.is_finite() {
                self.noise_mult.clamp(0.0, 2.0)
            } else {
                1.0
            },
            decay_mult: if self.decay_mult.is_finite() {
                self.decay_mult.clamp(0.05, 4.0)
            } else {
                1.0
            },
            waveform: self.waveform,
        }
    }
}

/// Clamp volume to a finite `0.0..=1.0` value.
fn sanitize_volume(volume: f32) -> f32 {
    if volume.is_finite() {
        volume.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Sonic character preset managed by [`Provider`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SoundProfile {
    /// Balanced tactile mechanical switch feel (default).
    #[default]
    Mechanical,
    /// Gentle, warm sine-based feedback with minimal click transient.
    Soft,
    /// High-clarity crisp snap with shorter decay.
    Crisp,
    /// Fully custom synthesis parameters.
    Custom(SoundTuner),
}

impl SoundProfile {
    /// Returns the stable preset name (`"mechanical"`, `"soft"`, `"crisp"`, or `"custom"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mechanical => "mechanical",
            Self::Soft => "soft",
            Self::Crisp => "crisp",
            Self::Custom(_) => "custom",
        }
    }

    /// Resolve this profile into concrete [`SoundTuner`] synthesis parameters.
    pub fn tuner(self) -> SoundTuner {
        match self {
            Self::Mechanical => SoundTuner {
                pitch_mult: 1.0,
                noise_mult: 1.0,
                decay_mult: 1.0,
                waveform: SoundWaveform::Triangle,
            },
            Self::Soft => SoundTuner {
                pitch_mult: 0.78,
                noise_mult: 0.25,
                decay_mult: 1.25,
                waveform: SoundWaveform::Sine,
            },
            Self::Crisp => SoundTuner {
                pitch_mult: 1.28,
                noise_mult: 0.6,
                decay_mult: 0.85,
                waveform: SoundWaveform::Triangle,
            },
            Self::Custom(tuner) => tuner.sanitized(),
        }
    }

    /// Parse a persisted preset name into [`SoundProfile`].
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "mechanical" => Some(Self::Mechanical),
            "soft" => Some(Self::Soft),
            "crisp" => Some(Self::Crisp),
            _ => None,
        }
    }
}

/// Reactive tactile sound context returned by [`use_sound`] and [`try_use_sound`].
#[derive(Clone, Copy)]
pub struct SoundContext {
    /// Whether tactile sound playback is currently enabled.
    pub enabled: Memo<bool>,
    /// Current active [`SoundProfile`].
    pub profile: Memo<SoundProfile>,
    /// Master volume (`0.0..=1.0`, internally scaled to a subtle UI headroom).
    pub volume: Memo<f32>,
    /// Whether playback is automatically suppressed under `prefers-reduced-motion: reduce`.
    pub respect_reduced_motion: Memo<bool>,
    /// Enable or mute tactile sound globally.
    pub set_enabled: Callback<bool>,
    /// Switch the active [`SoundProfile`].
    pub set_profile: Callback<SoundProfile>,
    /// Set master volume (`0.0..=1.0`).
    pub set_volume: Callback<f32>,
}

impl SoundContext {
    /// Toggle sound on or off; plays [`SoundEvent::ToggleOn`] immediately when unmuting.
    pub fn toggle(&self) {
        let next = !(self.enabled)();
        self.set_enabled.call(next);
        if next {
            let tuner = (self.profile)().tuner().sanitized();
            dispatch_web_audio(
                SoundEvent::ToggleOn,
                tuner,
                sanitize_volume((self.volume)()),
                (self.respect_reduced_motion)(),
            );
        }
    }

    /// Play a [`SoundEvent`] using the active profile and volume (no-op when disabled or silent).
    pub fn play(&self, event: SoundEvent) {
        if event == SoundEvent::Silent || !(self.enabled)() {
            return;
        }
        let vol = sanitize_volume((self.volume)());
        if vol <= 0.001 {
            return;
        }
        dispatch_web_audio(
            event,
            (self.profile)().tuner().sanitized(),
            vol,
            (self.respect_reduced_motion)(),
        );
    }

    /// Play a [`SoundEvent`] with a one-off custom [`SoundTuner`] override.
    pub fn play_custom(&self, event: SoundEvent, tuner: SoundTuner) {
        if event == SoundEvent::Silent || !(self.enabled)() {
            return;
        }
        let vol = sanitize_volume((self.volume)());
        if vol <= 0.001 {
            return;
        }
        dispatch_web_audio(
            event,
            tuner.sanitized(),
            vol,
            (self.respect_reduced_motion)(),
        );
    }
}

/// Access the nearest [`Provider`]'s reactive [`SoundContext`].
pub fn use_sound() -> SoundContext {
    use_context::<SoundContext>()
}

/// Safely try to access the nearest [`Provider`]'s [`SoundContext`], returning `None` if absent.
pub fn try_use_sound() -> Option<SoundContext> {
    try_use_context::<SoundContext>()
}

/// Play a [`SoundEvent`] if a [`Provider`] is mounted and enabled; zero-cost no-op otherwise.
pub fn play_sound(event: SoundEvent) {
    if let Some(ctx) = try_use_sound() {
        ctx.play(event);
    }
}

/// Procedural Web Audio API bootstrap script (cached on `window.__dxTactileSound`).
/// Kept public for inspection/testing and shared across WASM + Desktop/Mobile WebView.
pub const WEB_AUDIO_SYNTH_SCRIPT: &str = r#"(function(){
if (window.__dxTactileSound) return window.__dxTactileSound;
let ctx = null, noiseBuf = null, lastDetent = 0;
const lastPlayed = Object.create(null);
function safeNum(v, fallback, min, max) {
  return Number.isFinite(v) ? Math.min(max, Math.max(min, v)) : fallback;
}
function ensure() {
  if (!ctx) {
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return null;
    ctx = new AC();
  }
  if (ctx.state === 'suspended') { ctx.resume().catch(function(){}); }
  if (!noiseBuf && ctx) {
    const len = Math.floor(ctx.sampleRate * 0.05);
    noiseBuf = ctx.createBuffer(1, len, ctx.sampleRate);
    const data = noiseBuf.getChannelData(0);
    for (let i = 0; i < len; i++) data[i] = Math.random() * 2 - 1;
  }
  return ctx;
}
window.__dxTactileSound = {
  haptic: false,
  play: function(kind, pitch, noise, wave, decay, volume, respectReducedMotion) {
    if (kind === 'silent') return;
    if (respectReducedMotion && window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const now = (window.performance && performance.now) ? performance.now() : Date.now();
    if (now - (lastPlayed[kind] || 0) < 20) return;
    lastPlayed[kind] = now;
    if (kind === 'detent') {
      if (now - lastDetent < 28) return;
      lastDetent = now;
    }
    const vol = safeNum(volume, 0, 0, 1);
    const isCoarse = !!(window.matchMedia && window.matchMedia('(pointer: coarse)').matches);
    if (window.__dxTactileSound.haptic && (vol <= 0.001 || isCoarse) && navigator && typeof navigator.vibrate === 'function') {
      try { navigator.vibrate(8); } catch (_) {}
    }
    if (vol <= 0.001) return;
    const p = safeNum(pitch, 1, 0.25, 4.0);
    const n = safeNum(noise, 1, 0.0, 2.0);
    const d = safeNum(decay, 1, 0.05, 4.0);
    const c = ensure();
    if (!c) return;
    const t = c.currentTime;
    const master = c.createGain();
    master.gain.value = vol * 0.14;
    master.connect(c.destination);
    if (kind === 'success') {
      [1046.5, 1318.5].forEach(function(freq, idx) {
        const osc = c.createOscillator(), g = c.createGain();
        const start = t + idx * 0.055;
        const dur = Math.max(0.01, (idx === 0 ? 0.085 : 0.14) * d);
        osc.type = 'sine';
        osc.frequency.setValueAtTime(freq, start);
        g.gain.setValueAtTime(0.001, start);
        g.gain.linearRampToValueAtTime(0.55, start + 0.004);
        g.gain.exponentialRampToValueAtTime(0.001, start + dur);
        osc.connect(g); g.connect(master);
        osc.start(start); osc.stop(start + dur + 0.01);
      });
      return;
    }
    if (kind === 'error') {
      [[175, 115, 0], [145, 95, 0.075]].forEach(function(pair) {
        const osc = c.createOscillator(), g = c.createGain();
        const start = t + pair[2];
        const dur = Math.max(0.01, 0.065 * d);
        osc.type = 'triangle';
        osc.frequency.setValueAtTime(pair[0], start);
        osc.frequency.exponentialRampToValueAtTime(pair[1], start + dur);
        g.gain.setValueAtTime(0.001, start);
        g.gain.linearRampToValueAtTime(0.6, start + 0.003);
        g.gain.exponentialRampToValueAtTime(0.001, start + dur);
        osc.connect(g); g.connect(master);
        osc.start(start); osc.stop(start + dur + 0.01);
      });
      return;
    }
    const osc = c.createOscillator(), g = c.createGain();
    osc.type = kind === 'pop' ? 'sine' : wave;
    let f0 = 860, f1 = 280, dur = 0.015, nFreq = 2600, nDur = 0.009, nGain = 0.32, amp = 0.7;
    if (kind === 'toggleOn')  { f0 = 480; f1 = 920; dur = 0.03; nFreq = 3000; nDur = 0.008; nGain = 0.22; }
    if (kind === 'toggleOff') { f0 = 620; f1 = 290; dur = 0.03; nFreq = 1800; nDur = 0.008; nGain = 0.18; }
    if (kind === 'pop')       { f0 = 290; f1 = 680; dur = 0.042; nGain = 0; }
    if (kind === 'detent')    { f0 = 1150; f1 = 520; dur = 0.008; nFreq = 3400; nDur = 0.005; nGain = 0.14; amp = 0.35; }
    const totalDur = Math.max(0.005, dur * d);
    osc.frequency.setValueAtTime(Math.max(40, f0 * p), t);
    osc.frequency.exponentialRampToValueAtTime(Math.max(40, f1 * p), t + totalDur);
    g.gain.setValueAtTime(0.001, t);
    g.gain.linearRampToValueAtTime(amp, t + 0.0015);
    g.gain.exponentialRampToValueAtTime(0.001, t + totalDur);
    osc.connect(g); g.connect(master);
    osc.start(t); osc.stop(t + totalDur + 0.01);
    if (nGain > 0 && n > 0 && noiseBuf) {
      const src = c.createBufferSource();
      src.buffer = noiseBuf;
      const bp = c.createBiquadFilter();
      bp.type = 'bandpass';
      bp.frequency.value = Math.max(40, nFreq * p);
      bp.Q.value = 1.8;
      const ng = c.createGain();
      ng.gain.setValueAtTime(Math.max(0.001, nGain * n), t);
      ng.gain.exponentialRampToValueAtTime(0.001, t + nDur);
      src.connect(bp); bp.connect(ng); ng.connect(master);
      src.start(t); src.stop(t + nDur + 0.005);
    }
  }
};
return window.__dxTactileSound;
})();"#;

#[cfg(all(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    any(feature = "desktop", feature = "mobile")
))]
static SYNTH_BOOTSTRAPPED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[cfg(any(
    all(target_arch = "wasm32", target_os = "unknown"),
    feature = "desktop",
    feature = "mobile"
))]
fn format_play_call(
    event: SoundEvent,
    tuner: SoundTuner,
    volume: f32,
    respect_reduced_motion: bool,
) -> String {
    let tuner = tuner.sanitized();
    let volume = sanitize_volume(volume);
    format!(
        "window.__dxTactileSound && window.__dxTactileSound.play({:?}, {}, {}, {:?}, {}, {}, {});",
        event.as_str(),
        tuner.pitch_mult,
        tuner.noise_mult,
        tuner.waveform.as_str(),
        tuner.decay_mult,
        volume,
        respect_reduced_motion
    )
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn set_haptic_flag(enabled: bool) {
    let script = format!(
        "if (!window.__dxTactileSound) {{ {WEB_AUDIO_SYNTH_SCRIPT}; }} if (window.__dxTactileSound) window.__dxTactileSound.haptic = {enabled};"
    );
    if let Ok(func) = js_sys::Function::new_no_args(&script).call0(&wasm_bindgen::JsValue::NULL) {
        let _ = func;
    }
}

#[cfg(all(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    any(feature = "desktop", feature = "mobile")
))]
fn set_haptic_flag(enabled: bool) {
    let script = if !SYNTH_BOOTSTRAPPED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        format!(
            "{WEB_AUDIO_SYNTH_SCRIPT}; if (window.__dxTactileSound) window.__dxTactileSound.haptic = {enabled};"
        )
    } else {
        format!("if (window.__dxTactileSound) window.__dxTactileSound.haptic = {enabled};")
    };
    let _ = dioxus_document::eval(&script);
}

#[cfg(all(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    not(any(feature = "desktop", feature = "mobile"))
))]
fn set_haptic_flag(_enabled: bool) {}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn dispatch_web_audio(
    event: SoundEvent,
    tuner: SoundTuner,
    volume: f32,
    respect_reduced_motion: bool,
) {
    let call = format_play_call(event, tuner, volume, respect_reduced_motion);
    let already_cached = web_sys::window()
        .and_then(|win| {
            js_sys::Reflect::has(&win, &wasm_bindgen::JsValue::from_str("__dxTactileSound")).ok()
        })
        .unwrap_or(false);
    let script = if already_cached {
        call
    } else {
        format!("{WEB_AUDIO_SYNTH_SCRIPT}; {call}")
    };
    if let Ok(func) = js_sys::Function::new_no_args(&script).call0(&wasm_bindgen::JsValue::NULL) {
        let _ = func;
    }
}

#[cfg(all(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    any(feature = "desktop", feature = "mobile")
))]
fn dispatch_web_audio(
    event: SoundEvent,
    tuner: SoundTuner,
    volume: f32,
    respect_reduced_motion: bool,
) {
    let call = format_play_call(event, tuner, volume, respect_reduced_motion);
    let script = if !SYNTH_BOOTSTRAPPED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        format!("{WEB_AUDIO_SYNTH_SCRIPT}; {call}")
    } else {
        call
    };
    let _ = dioxus_document::eval(&script);
}

#[cfg(all(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    not(any(feature = "desktop", feature = "mobile"))
))]
fn dispatch_web_audio(
    _event: SoundEvent,
    _tuner: SoundTuner,
    _volume: f32,
    _respect_reduced_motion: bool,
) {
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn read_persisted(key: &str) -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()
        .flatten()?
        .get_item(key)
        .ok()
        .flatten()
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn read_persisted(_key: &str) -> Option<String> {
    None
}

fn read_persisted_bool(key: &str) -> Option<bool> {
    let raw = read_persisted(key)?;
    match raw.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn read_persisted_profile(key: &str) -> Option<SoundProfile> {
    let raw = read_persisted(&format!("{key}:profile"))?;
    SoundProfile::parse(&raw)
}

fn read_persisted_volume(key: &str) -> Option<f32> {
    let raw = read_persisted(&format!("{key}:volume"))?;
    raw.trim()
        .parse::<f32>()
        .ok()
        .filter(|v| v.is_finite())
        .map(sanitize_volume)
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn write_persisted(key: &str, value: &str) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item(key, value);
        }
    }
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn write_persisted(_key: &str, _value: &str) {}

/// Props for [`Provider`].
#[derive(Props, Clone, PartialEq)]
pub struct ProviderProps {
    /// Controlled enabled state.
    #[props(default)]
    pub enabled: ReadSignal<Option<bool>>,
    /// Initial enabled state when uncontrolled (defaults to `false` — opt-in).
    #[props(default = false)]
    pub default_enabled: bool,
    /// Callback fired when enabled state changes.
    #[props(default)]
    pub on_enabled_change: Callback<bool>,

    /// Controlled active [`SoundProfile`].
    #[props(default)]
    pub profile: ReadSignal<Option<SoundProfile>>,
    /// Initial [`SoundProfile`] when uncontrolled (defaults to [`SoundProfile::Mechanical`]).
    #[props(default)]
    pub default_profile: SoundProfile,
    /// Callback fired when [`SoundProfile`] changes.
    #[props(default)]
    pub on_profile_change: Callback<SoundProfile>,

    /// Controlled master volume (`0.0..=1.0`).
    #[props(default)]
    pub volume: ReadSignal<Option<f32>>,
    /// Initial volume when uncontrolled (defaults to `0.75`).
    #[props(default = 0.75)]
    pub default_volume: f32,
    /// Callback fired when volume changes.
    #[props(default)]
    pub on_volume_change: Callback<f32>,

    /// Suppress playback automatically when `prefers-reduced-motion: reduce` is active (default `true`).
    #[props(default = true)]
    pub respect_reduced_motion: ReadSignal<bool>,

    /// Optional `navigator.vibrate(8)` haptic fallback when muted or on coarse pointers (default `false`).
    #[props(default = false)]
    pub haptic_fallback: bool,

    /// Optional `localStorage` key prefix to persist enabled state, profile, and volume across sessions.
    #[props(default)]
    pub persist_key: Option<String>,

    /// Child elements that can consume [`use_sound`] / [`try_use_sound`].
    pub children: Element,
}

/// Root headless tactile sound provider.
#[component]
pub fn Provider(props: ProviderProps) -> Element {
    let initial_enabled = props
        .persist_key
        .as_deref()
        .and_then(read_persisted_bool)
        .unwrap_or(props.default_enabled);
    let initial_profile = props
        .persist_key
        .as_deref()
        .and_then(read_persisted_profile)
        .unwrap_or(props.default_profile);
    let initial_volume = props
        .persist_key
        .as_deref()
        .and_then(read_persisted_volume)
        .unwrap_or_else(|| sanitize_volume(props.default_volume));

    let (enabled, set_enabled) =
        use_controlled(props.enabled, initial_enabled, props.on_enabled_change);
    let (profile, set_profile) =
        use_controlled(props.profile, initial_profile, props.on_profile_change);
    let (volume, set_volume) = use_controlled(props.volume, initial_volume, props.on_volume_change);
    let respect_reduced_motion = use_memo(move || (props.respect_reduced_motion)());
    let haptic_fallback = props.haptic_fallback;

    use_effect(move || {
        set_haptic_flag(haptic_fallback);
    });

    let persist_key = props.persist_key.clone();
    use_effect(move || {
        let on = enabled();
        let prof = profile();
        let vol = sanitize_volume(volume());
        if let Some(ref key) = persist_key {
            write_persisted(key, if on { "true" } else { "false" });
            if !matches!(prof, SoundProfile::Custom(_)) {
                write_persisted(&format!("{key}:profile"), prof.as_str());
            }
            write_persisted(&format!("{key}:volume"), &format!("{vol:.3}"));
        }
    });

    use_context_provider(|| SoundContext {
        enabled,
        profile,
        volume,
        respect_reduced_motion,
        set_enabled,
        set_profile,
        set_volume,
    });

    rsx! {
        {props.children}
    }
}

/// Props for [`Region`] — a scoped sound override wrapper.
#[derive(Props, Clone, PartialEq)]
pub struct RegionProps {
    /// When `true`, silences all nested interactive components within this subtree.
    #[props(default = false)]
    pub disabled: ReadSignal<bool>,
    /// Optional [`SoundProfile`] override for this subtree (e.g., `Crisp` for a keypad).
    #[props(default)]
    pub profile: ReadSignal<Option<SoundProfile>>,
    /// Optional volume multiplier override (`0.0..=1.0`) for this subtree.
    #[props(default)]
    pub volume: ReadSignal<Option<f32>>,
    /// Nested children receiving the scoped [`SoundContext`].
    pub children: Element,
}

/// Scoped headless sound override region (e.g., silence a media/reading view or give a keypad
/// its own [`SoundProfile`]).
#[component]
pub fn Region(props: RegionProps) -> Element {
    let parent = try_use_sound();
    let noop_bool = use_callback(|_: bool| {});
    let noop_profile = use_callback(|_: SoundProfile| {});
    let noop_vol = use_callback(|_: f32| {});

    let disabled_sig = props.disabled;
    let profile_sig = props.profile;
    let volume_sig = props.volume;

    let enabled = use_memo(move || {
        if disabled_sig() {
            false
        } else {
            parent.is_some_and(|p| (p.enabled)())
        }
    });
    let profile = use_memo(move || {
        profile_sig()
            .or_else(|| parent.map(|p| (p.profile)()))
            .unwrap_or_default()
    });
    let volume = use_memo(move || {
        sanitize_volume(
            volume_sig()
                .or_else(|| parent.map(|p| (p.volume)()))
                .unwrap_or(0.75),
        )
    });
    let respect_reduced_motion =
        use_memo(move || parent.map(|p| (p.respect_reduced_motion)()).unwrap_or(true));

    use_context_provider(|| SoundContext {
        enabled,
        profile,
        volume,
        respect_reduced_motion,
        set_enabled: parent.map(|p| p.set_enabled).unwrap_or(noop_bool),
        set_profile: parent.map(|p| p.set_profile).unwrap_or(noop_profile),
        set_volume: parent.map(|p| p.set_volume).unwrap_or(noop_vol),
    });

    rsx! {
        {props.children}
    }
}

/// Props for [`Toggle`].
#[derive(Props, Clone, PartialEq)]
pub struct ToggleProps {
    /// Additional HTML attributes applied to the toggle button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional button label/icon children.
    pub children: Element,
}

/// Headless mute/unmute button bound to the nearest [`Provider`].
#[component]
pub fn Toggle(props: ToggleProps) -> Element {
    let sound = use_sound();
    let is_on = (sound.enabled)();

    rsx! {
        button {
            r#type: "button",
            aria_pressed: if is_on { "true" } else { "false" },
            "data-sound-enabled": if is_on { "true" } else { "false" },
            "data-sound-profile": (sound.profile)().as_str(),
            onclick: move |_| sound.toggle(),
            ..props.attributes,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_profile_tuner_and_parse_work() {
        assert_eq!(
            SoundProfile::parse("mechanical"),
            Some(SoundProfile::Mechanical)
        );
        assert_eq!(SoundProfile::parse("soft"), Some(SoundProfile::Soft));
        assert_eq!(SoundProfile::parse("crisp"), Some(SoundProfile::Crisp));
        assert_eq!(SoundProfile::parse("unknown"), None);
        assert_eq!(SoundProfile::Soft.tuner().waveform, SoundWaveform::Sine);
        assert_eq!(
            SoundProfile::Crisp.tuner().waveform,
            SoundWaveform::Triangle
        );
    }

    #[test]
    fn sound_tuner_and_volume_sanitize_non_finite_values() {
        let bad = SoundTuner {
            pitch_mult: f32::NAN,
            noise_mult: f32::INFINITY,
            decay_mult: -1.0,
            waveform: SoundWaveform::Sine,
        }
        .sanitized();
        assert_eq!(bad.pitch_mult, 1.0);
        assert_eq!(bad.noise_mult, 1.0);
        assert_eq!(bad.decay_mult, 0.05);
        assert_eq!(sanitize_volume(f32::NAN), 0.0);
        assert_eq!(sanitize_volume(2.5), 1.0);
        assert_eq!(sanitize_volume(-0.2), 0.0);
    }

    #[test]
    fn sound_provider_region_and_toggle_render_via_ssr() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Provider {
                    default_enabled: true,
                    default_profile: SoundProfile::Crisp,
                    Toggle { "Mute" }
                    Region { disabled: true,
                        Toggle { "Silenced Region" }
                    }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-sound-enabled="true""#));
        assert!(html.contains(r#"data-sound-profile="crisp""#));
        assert!(html.contains(r#"data-sound-enabled="false""#));
        assert!(html.contains(r#"aria-pressed="true""#));
        assert!(html.contains(r#"aria-pressed="false""#));
    }
}
