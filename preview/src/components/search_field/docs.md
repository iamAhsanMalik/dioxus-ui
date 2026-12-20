A keyboard-first search input with optional scope selector, global shortcut binding, instant clear button, and accessible live result filtering.

## Import

```rust
use dioxus::prelude::*;
use dioxus_components::SearchField;
```

## Keyboard & Accessibility

- Global shortcut (`/` or `⌘K`) focuses the input when enabled
- `Escape` clears or dismisses the active scope menu cleanly
- Full 16px mobile input font floor to prevent iOS Safari auto-zoom
