The textarea element is used to allow users to enter multi-line text input in a user interface.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add textarea`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::textarea::{Textarea, TextareaVariant};
```

## Component Structure

```rust
textarea {
    // Global html attributes
    class: "dx-textarea",
    "data-style": "default",
    // Children
    {children}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Textarea` | `Inline props` | `Textarea` sub-component. |

## Props & API Reference

### `Textarea`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `oninput` | `Option<EventHandler<FormEvent>>` | `None` | — |
| `onchange` | `Option<EventHandler<FormEvent>>` | `None` | — |
| `oninvalid` | `Option<EventHandler<FormEvent>>` | `None` | — |
| `onselect` | `Option<EventHandler<SelectionEvent>>` | `None` | — |
| `onselectionchange` | `Option<EventHandler<SelectionEvent>>` | `None` | — |
| `onfocus` | `Option<EventHandler<FocusEvent>>` | `None` | — |
| `onblur` | `Option<EventHandler<FocusEvent>>` | `None` | — |
| `onfocusin` | `Option<EventHandler<FocusEvent>>` | `None` | — |
| `onfocusout` | `Option<EventHandler<FocusEvent>>` | `None` | — |
| `onkeydown` | `Option<EventHandler<KeyboardEvent>>` | `None` | — |
| `onkeypress` | `Option<EventHandler<KeyboardEvent>>` | `None` | — |
| `onkeyup` | `Option<EventHandler<KeyboardEvent>>` | `None` | — |
| `oncompositionstart` | `Option<EventHandler<CompositionEvent>>` | `None` | — |
| `oncompositionupdate` | `Option<EventHandler<CompositionEvent>>` | `None` | — |
| `oncompositionend` | `Option<EventHandler<CompositionEvent>>` | `None` | — |
| `oncopy` | `Option<EventHandler<ClipboardEvent>>` | `None` | — |
| `oncut` | `Option<EventHandler<ClipboardEvent>>` | `None` | — |
| `onpaste` | `Option<EventHandler<ClipboardEvent>>` | `None` | — |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `TextareaVariant` | `Default`, `Fade`, `Outline`, `Ghost` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-style` | Visual style variant hook used by CSS modules and Tailwind selectors. |

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
