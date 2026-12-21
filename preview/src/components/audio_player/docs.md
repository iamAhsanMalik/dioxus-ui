An accessible HTML5 audio player with playlist management, seek bar, volume and mute controls, shuffle, repeat modes, and a compact mini-bar variant.

## Import

```rust
use dioxus::prelude::*;
use dioxus_components::AudioPlayer;
use dioxus_primitives::AudioPlayer::AudioTrack;
```

## Features

- Real `<audio>` element synchronization for play/pause, seek, mute, volume, and playback rate
- Shuffle and `RepeatMode::One` / `RepeatMode::All` / `RepeatMode::Off` playlist traversal
- Accessible button-based playlist rows with `aria-pressed` and 44px touch targets
