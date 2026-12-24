Renders CommonMark and GitHub-flavored Markdown content with headings, code blocks, callouts, task lists, and optional table of contents.

> Built on the headless `dioxus_primitives::Markdown` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add markdown`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::markdown::{
    Markdown, MarkdownSize, MarkdownBlock, MarkdownCalloutKind, InlineSpan, TocItem,
    extract_toc, is_safe_markdown_url, parse_inline_spans, parse_markdown_blocks, slugify_heading,
};
```

## Component Structure

```rust
Markdown {
    content: "# Release Notes\n\n> [!NOTE]\n> Media primitives ready.\n\n- [x] VideoPlayer\n- [x] AudioPlayer\n".to_string(),
    size: MarkdownSize::Md,
    show_toc: true,
}
```

## Props & API Reference

### `Markdown`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `content` | `String` | required | Raw Markdown source text to parse and render. |
| `size` | `MarkdownSize` | `MarkdownSize::Md` | Typography scale preset (`Sm`, `Md`, `Lg`). |
| `show_toc` | `bool` | `false` | Renders an extracted Table of Contents navigation block when `true`. |
| `attributes` | `Vec<Attribute>` | `[]` | Forwarded HTML `GlobalAttributes` merged onto the root `<article>` element. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `MarkdownSize` | `Sm`, `Md` (default), `Lg` |
| `MarkdownCalloutKind` | `Note`, `Tip`, `Warning`, `Caution` |

### Re-exported Helpers & Types

| Item | Description |
| :--- | :--- |
| `TocItem` | Struct with `pub level: u8`, `pub id: String`, `pub text: String`. |
| `MarkdownBlock` | Parsed block AST enum (including `Heading`). |
| `InlineSpan` | Parsed inline AST enum (`Text`, `Strong`, `Emphasis`, `Strikethrough`, `Code`, `Image`, etc.). |
| `extract_toc` | Extracts `Vec<TocItem>` from parsed Markdown content. |
| `parse_markdown_blocks` | Parses Markdown source into block nodes. |
| `parse_inline_spans` | Parses inline formatting spans. |
| `slugify_heading` | Generates anchor IDs from heading text. |
| `is_safe_markdown_url` | Validates link/image URL safety. |

## Styling & Data Attributes

| Attribute | Description |
| :--- | :--- |
| `data-size` | Typography scale hook (`sm`, `md`, `lg`). |
| `data-callout` | Callout kind hook (`note`, `tip`, `warning`, `caution`). |
| `data-checked` | Task list checkbox state hook applied by the primitive. |
| `data-copied` | Code block copy-state hook applied by the primitive. |
| `data-lang` | Fenced code block language identifier hook. |
| `data-level` | Heading level hook. |
| `data-slot` | Structural slot hook applied by the primitive. |

## Accessibility

- **ARIA Attributes:** `aria-label` applied by the primitive where needed.
- Renders semantic `<article>` markup with structured headings, lists, and keyboard-focusable interactive elements.
