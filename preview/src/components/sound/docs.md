A zero-asset procedural Web Audio tactile sound system with configurable profiles (`Muted`, `Mechanical`, `Soft`, `Crisp`), scoped `SoundRegion` overrides, optional persistence, and coarse-pointer haptic fallback.

## Import

```rust
use dioxus::prelude::*;
use dioxus_components::Sound;
use dioxus_components::sound::{play_sound, SoundEvent, SoundProfile};
```

## Features

- Cached `window.__dxTactileSound` synth engine with 20ms per-event cooldown
- Respects `prefers-reduced-motion` and persists enabled state, profile, and volume
- Keyboard-accessible `Sound::Toggle` and `Sound::ProfilePicker` controls
