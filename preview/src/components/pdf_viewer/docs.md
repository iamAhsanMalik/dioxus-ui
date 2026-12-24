# PDF Viewer

Document viewer shell with toolbar, zoom controls, and accessible page navigation.

## Installation

```bash
dx components add pdf_viewer
```

## Usage

```rust
use dioxus::prelude::*;
use dioxus_components::pdf_viewer::PdfViewer;

#[component]
fn Example() -> Element {
    rsx! {
        PdfViewer {}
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
