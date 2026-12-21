An accessible HTML5 video player with real `<video>` state synchronization, chapter navigation, subtitle toggling, interactive quality switching, and media keyboard shortcuts.

## Import

```rust
use dioxus::prelude::*;
use dioxus_components::VideoPlayer;
use dioxus_components::video_player::{VideoChapter, VideoQuality};
```

## Keyboard Shortcuts

- `Space` / `K`: Toggle play/pause
- `J` / `L` or `ArrowLeft` / `ArrowRight`: Seek backward/forward
- `M`: Toggle mute · `F`: Toggle fullscreen
