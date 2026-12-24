Procedural Web Audio tactile sound engine with opt-in `SoundProvider`, scoped `SoundRegion`, mute/unmute `SoundToggle`, and segmented `SoundProfilePicker`.

> Built on the headless `dioxus_primitives::Sound` primitive with zero external audio files and zero `document::eval` overhead. Respects `prefers-reduced-motion` and optional `localStorage` persistence.

## Import

Install via the CLI (`dx components add sound`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::sound::{
    SoundProvider, SoundRegion, SoundToggle, SoundProfilePicker, SoundControlSize,
    play_sound, use_sound, try_use_sound, SoundContext, SoundEvent, SoundProfile, SoundTuner,
};
```

## Component Structure

```rust
SoundProvider {
    default_enabled: false,
    default_profile: SoundProfile::Mechanical,
    SoundToggle { size: SoundControlSize::Md, show_label: true }
    SoundProfilePicker { size: SoundControlSize::Md, show_muted_option: true }
    SoundRegion {
        profile: Some(SoundProfile::Soft),
        // Descendant components inherit Soft profile
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `SoundProvider` | `Sound::ProviderProps` | Root context provider configuring enabled state, sound profile, volume, persistence, and reduced-motion behavior. |
| `SoundRegion` | `Sound::RegionProps` | Scoped override container for disabling sound or switching profile/volume for a subtree. |
| `SoundToggle` | `Inline props` | Styled mute/unmute button with Lucide `Volume2` / `VolumeX` icons and optional label. |
| `SoundProfilePicker` | `Inline props` | Segmented control for selecting `Muted`, `Mechanical`, `Soft`, or `Crisp` sound profiles. |

## Props & API Reference

### `SoundProvider`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `enabled` | `ReadSignal<Option<bool>>` | `None` | Controlled enabled state. |
| `default_enabled` | `bool` | `false` | Initial uncontrolled enabled state (opt-in by default). |
| `on_enabled_change` | `Callback<bool>` | `default` | Called when the enabled state changes. |
| `profile` | `ReadSignal<Option<SoundProfile>>` | `None` | Controlled active sound profile. |
| `default_profile` | `SoundProfile` | `SoundProfile::Mechanical` | Initial uncontrolled sound profile. |
| `on_profile_change` | `Callback<SoundProfile>` | `default` | Called when the active profile changes. |
| `volume` | `ReadSignal<Option<f32>>` | `None` | Controlled master volume (`0.0..=1.0`). |
| `default_volume` | `f32` | `0.5` | Initial uncontrolled volume. |
| `on_volume_change` | `Callback<f32>` | `default` | Called when the volume changes. |
| `respect_reduced_motion` | `bool` | `true` | Automatically silences tactile audio when `prefers-reduced-motion: reduce` is active. |
| `haptic_fallback` | `bool` | `false` | Enables optional haptic vibration fallback where supported. |
| `persist_key` | `Option<String>` | `None` | Optional `localStorage` key to persist user audio preferences. |
| `children` | `Element` | required | Application subtree receiving sound context. |

### `SoundRegion`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `disabled` | `bool` | `false` | Silences sound events inside this region. |
| `profile` | `Option<SoundProfile>` | `None` | Overrides the active `SoundProfile` for descendants. |
| `volume` | `Option<f32>` | `None` | Overrides the volume for descendants. |
| `children` | `Element` | required | Scoped subtree. |

### `SoundToggle`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `size` | `SoundControlSize` | `SoundControlSize::Md` | Size preset (`Sm`, `Md`, `Lg`). |
| `show_label` | `bool` | `true` | Renders text label next to the volume icon. |
| `on_label` | `String` | `"Sound On".to_string()` | Label shown when sound is enabled. |
| `off_label` | `String` | `"Muted".to_string()` | Label shown when sound is muted. |
| `attributes` | `Vec<Attribute>` | `[]` | Forwarded HTML `GlobalAttributes`. |

### `SoundProfilePicker`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `size` | `SoundControlSize` | `SoundControlSize::Md` | Size preset (`Sm`, `Md`, `Lg`). |
| `show_muted_option` | `bool` | `true` | Includes the `Muted` segment alongside profile presets. |
| `attributes` | `Vec<Attribute>` | `[]` | Forwarded HTML `GlobalAttributes`. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `SoundControlSize` | `Sm`, `Md` (default), `Lg` |
| `SoundProfile` | `Mechanical` (default), `Soft`, `Crisp`, `Custom(SoundTuner)` |
| `SoundEvent` | `Tick`, `ToggleOn`, `ToggleOff`, `Pop`, `Detent`, `Success`, `Error`, `Silent` |

## Styling & Data Attributes

| Attribute | Description |
| :--- | :--- |
| `data-slot` | Structural slot hooks (`sound-toggle`, `sound-profile-picker`). |
| `data-size` | Control size preset (`sm`, `md`, `lg`). |
| `data-active` | Present on the currently active profile button. |

## Accessibility

- **Opt-In Audio:** Disabled by default (`default_enabled: false`) and respects `prefers-reduced-motion` (`respect_reduced_motion: true`).
- **Keyboard & ARIA:** `SoundToggle` and `SoundProfilePicker` use native `<button>` controls with `aria-pressed` states operable via `Tab`, `Enter`, and `Space`.
