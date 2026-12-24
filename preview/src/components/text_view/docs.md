TextView parses Markdown blocks in pure Rust without `innerHTML`, rendering semantic headings, lists, blockquotes, and copyable code blocks.

> Built on the headless `dioxus_primitives::TextView` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add text_view`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::TextView;
use dioxus_components::text_view::TextBlock;
```

## Component Structure

```rust
TextView::Root {
    source: "# Guide

- Fast
- Headless".to_string(),
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `TextView::Root` | `dioxus_primitives::TextView::RootProps` | `TextView::Root` sub-component. |
| `TextView::Content` | `dioxus_primitives::TextView::ContentProps` | `TextView::Content` sub-component. |
| `TextView::CodeBlock` | `dioxus_primitives::TextView::CodeBlockProps` | `TextView::CodeBlock` sub-component. |

## Props & API Reference

### `TextView::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `source` | `ReadSignal<String>` | `required` | Markdown or plain-text source string. |
| `on_copy_code` | `Callback<String>` | `default` | Optional callback invoked when a code block's Copy button is clicked. |

### `TextView::CodeBlock`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `language` | `String` | `default` | Language label (e.g., `"rust"`). |
| `code` | `String` | `required` | Raw code string. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `TextBlock` | `Paragraph`, `Quote`, `List` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-language` | State or structural hook `data-language` applied by the primitive. |
| `data-text-view-block` | State or structural hook `data-text-view-block` applied by the primitive. |
| `data-text-view-code-block` | State or structural hook `data-text-view-code-block` applied by the primitive. |
| `data-text-view-code-header` | State or structural hook `data-text-view-code-header` applied by the primitive. |
| `data-text-view-content` | State or structural hook `data-text-view-content` applied by the primitive. |
| `data-text-view-copy` | State or structural hook `data-text-view-copy` applied by the primitive. |
| `data-text-view-lang` | State or structural hook `data-text-view-lang` applied by the primitive. |
| `data-text-view-root` | State or structural hook `data-text-view-root` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** Semantic native HTML roles
- **ARIA Attributes:** `aria-label`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::TextView`.
