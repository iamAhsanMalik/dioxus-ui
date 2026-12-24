# Audio Player

Accessible inline audio playback widget with play/pause, seek scrub bar, mute toggle, and time display.

## Installation

```bash
dx components add audio_player
```

## Usage

```rust
use dioxus::prelude::*;
use dioxus_components::audio_player::AudioPlayer;

#[component]
fn Example() -> Element {
    rsx! {
        AudioPlayer {}
    }
}
```

## Features

- Zero `document::eval` — works cleanly across Web (WASM), Desktop, and Blitz renderers.
- Theme-aware CSS custom properties (`--dx-accent`, `--primary-color-*`, `--secondary-color-*`) for light, dark, and accent presets.
- Keyboard navigable controls with clear focus rings and semantic ARIA attributes.

## Accessibility

- Uses native interactive elements and `aria-label` / `aria-pressed` / `role` attributes so screen readers announce control state accurately.
- Respects `prefers-reduced-motion` and supports full keyboard operation via `Tab`, `Enter`, and `Space`.
