A structured PDF document viewer with page navigation, direct page-jump input, zoom clamping, 90-degree rotation, print and download controls, URL sanitization, and a responsive thumbnail rail.

## Import

```rust
use dioxus::prelude::*;
use dioxus_components::PdfViewer;
```

## Security & Mobile Ergonomics

- Rejects unsafe `javascript:`, `data:`, `vbscript:`, and protocol-relative `//` document URLs
- Strips existing `#fragment` values before appending `#page=...&zoom=...`
- Collapses the thumbnail rail into a horizontal strip below `40rem`
