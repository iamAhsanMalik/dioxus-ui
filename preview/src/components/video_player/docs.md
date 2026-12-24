Responsive HTML5 video player with play/pause, timeline seek bar, chapter markers, subtitle tracks, quality selector, playback speed, volume/mute, Picture-in-Picture, fullscreen, and keyboard shortcuts.

> Built on the headless `dioxus_primitives::VideoPlayer` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add video_player`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::video_player::{
    VideoPlayer, VideoPlayerVariant, VideoPlayerContext, format_media_time,
};
use dioxus_primitives::VideoPlayer::{VideoChapter, VideoQuality, VideoSubtitleTrack};
```

## Component Structure

```rust
VideoPlayer {
    src: "https://example.com/demo.mp4".to_string(),
    title: Some("Dioxus UI Walkthrough".to_string()),
    variant: VideoPlayerVariant::Default,
    default_duration: 120.0,
    show_controls: true,
    keyboard_shortcuts: true,
    chapters: vec![
        VideoChapter { title: "Intro".into(), start_secs: 0.0, end_secs: Some(30.0) },
        VideoChapter { title: "Primitives".into(), start_secs: 30.0, end_secs: None },
    ],
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `VideoPlayer` | `Inline props` | Styled video player wrapping `dioxus_primitives::VideoPlayer::Root`, viewport, optional title bar, chapter chips, and full transport controls. |

## Props & API Reference

### `VideoPlayer`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `src` | `String` | required | Primary video media URL. |
| `poster` | `Option<String>` | `None` | Optional poster image URL displayed before playback. |
| `title` | `Option<String>` | `None` | Optional title overlay rendered inside the video stage. |
| `default_duration` | `f64` | `0.0` | Initial fallback duration in seconds before media metadata loads. |
| `variant` | `VideoPlayerVariant` | `VideoPlayerVariant::Default` | Visual framing variant (`Default`, `Theater`, `Compact`). |
| `subtitles` | `Vec<VideoSubtitleTrack>` | `[]` | WebVTT `<track>` caption/subtitle descriptors. |
| `chapters` | `Vec<VideoChapter>` | `[]` | Clickable chapter jump chips rendered along the timeline. |
| `qualities` | `Vec<VideoQuality>` | `[]` | Selectable video quality tiers (e.g. `1080p`, `720p`). |
| `show_controls` | `bool` | `true` | Toggles the bottom transport and chapter control bar. |
| `keyboard_shortcuts` | `bool` | `true` | Enables Space/K play-pause, Arrow seek, M mute, and F fullscreen shortcuts. |
| `attributes` | `Vec<Attribute>` | `[]` | Forwarded HTML `GlobalAttributes` merged onto the root element. |

### Supporting Data Structs

| Struct | Fields |
| :--- | :--- |
| `VideoChapter` | `title: String`, `start_secs: f64`, `end_secs: Option<f64>` |
| `VideoSubtitleTrack` | `src: String`, `label: String`, `srclang: String`, `default: bool` |
| `VideoQuality` | `label: String`, `src: String` |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `VideoPlayerVariant` | `Default` (default), `Theater`, `Compact` |

## Styling & Data Attributes

| Attribute | Description |
| :--- | :--- |
| `data-variant` | Framing variant (`default`, `theater`, `compact`). |
| `data-slot` | Structural slot hook (`video-controls`). |
| `data-playing` | Playback state hook applied by the primitive. |
| `data-muted` | Mute state hook applied by the primitive. |
| `data-fullscreen` | Fullscreen state hook applied by the primitive. |

## Accessibility

- **ARIA Roles:** `role="region"`
- **ARIA Attributes:** `aria-label`, `aria-pressed` on toggle buttons (play/pause, mute, captions, Picture-in-Picture, fullscreen).
- **Keyboard Shortcuts:** Supports `Space` / `K` (play/pause), `ArrowLeft` / `ArrowRight` (seek), `M` (mute), and `F` (fullscreen) when `keyboard_shortcuts: true`.
