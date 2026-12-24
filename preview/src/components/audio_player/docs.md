Accessible inline audio playback widget with play/pause, seek scrub bar, shuffle/repeat, volume/mute controls, EQ preset badge, and optional playlist.

> Built on the headless `dioxus_primitives::AudioPlayer` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add audio_player`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::audio_player::{
    AudioPlayer, AudioPlayerContext, AudioPlayerVariant, EqPreset,
};
use dioxus_primitives::AudioPlayer::{AudioTrack, RepeatMode};
```

## Component Structure

```rust
AudioPlayer {
    variant: AudioPlayerVariant::Full,
    show_playlist: true,
    show_eq: true,
    tracks: vec![
        AudioTrack {
            id: "1".into(),
            title: "Dioxus Lo-Fi".into(),
            artist: "Selfima".into(),
            album: None,
            src: "https://example.com/t1.mp3".into(),
            cover: None,
            duration_secs: 185.0,
        },
    ],
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `AudioPlayer` | `Inline props` | Styled root audio player wrapping `dioxus_primitives::AudioPlayer::Root` with transport controls, seek bar, volume slider, optional EQ badge, and optional playlist. |

## Props & API Reference

### `AudioPlayer`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `tracks` | `Vec<AudioTrack>` | required | Playlist items loaded into the player. |
| `variant` | `AudioPlayerVariant` | `AudioPlayerVariant::Full` | Layout density variant (`Full`, `Compact`, `MiniBar`). |
| `show_playlist` | `bool` | `true` | Shows the clickable track list when `variant == AudioPlayerVariant::Full` and `tracks.len() > 1`. |
| `show_eq` | `bool` | `true` | Shows the active EQ preset badge when `variant != AudioPlayerVariant::MiniBar`. |
| `attributes` | `Vec<Attribute>` | `[]` | Forwarded HTML `GlobalAttributes` merged onto the root element. |

### `AudioTrack`

| Field | Type | Description |
| :--- | :--- | :--- |
| `id` | `String` | Unique track identifier. |
| `title` | `String` | Track title displayed in the player and playlist. |
| `artist` | `String` | Artist name displayed beneath the title. |
| `album` | `Option<String>` | Optional album name. |
| `src` | `String` | Media source URL. |
| `cover` | `Option<String>` | Optional cover image URL. |
| `duration_secs` | `f64` | Track duration in seconds. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `AudioPlayerVariant` | `Full` (default), `Compact`, `MiniBar` |
| `RepeatMode` | `Off` (default), `All`, `One` |
| `EqPreset` | `Flat` (default), `BassBoost`, `Vocal`, `Acoustic`, `Rock`, `Night` |

## Styling & Data Attributes

| Attribute | Description |
| :--- | :--- |
| `data-variant` | Layout density variant (`full`, `compact`, `mini-bar`). |
| `data-slot` | Structural slot hook (e.g. `audio-playlist`). |
| `data-active` | Present as `"true"` / `"false"` on playlist track buttons and active primitive triggers. |
| `data-playing` | Playback state hook applied by the primitive. |
| `data-muted` | Mute state hook applied by the primitive. |
| `data-shuffle` | Shuffle state hook applied by the primitive. |
| `data-repeat` | Active repeat mode hook applied by the primitive. |

## Accessibility

- **ARIA Roles:** `role="region"`
- **ARIA Attributes:** `aria-label` (defaults to `"Audio player"` on the primitive root), `aria-pressed` (on playlist track buttons and toggle triggers).
- Uses native button elements for all transport and playlist controls with keyboard operation via `Tab`, `Enter`, and `Space`.
