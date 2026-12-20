A pure-Rust Markdown renderer with GitHub-style callouts, task lists, tables, strikethrough, deduplicated heading anchors, copyable code blocks, safe link sanitization, and an optional table of contents.

## Import

```rust
use dioxus::prelude::*;
use dioxus_components::Markdown;
```

## Security & Accessibility

- Blocks `javascript:`, `data:`, `vbscript:`, and protocol-relative `//` URLs
- Applies `target="_blank"` and `rel="noopener noreferrer"` strictly to external `http://`/`https://` links
- Deduplicates heading slugs (`section`, `section-2`) with safe non-ASCII fallbacks
