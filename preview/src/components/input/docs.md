The input element is used to accept a text input from the user. It can be styled and configured to fit various use cases, such as forms or search bars.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add input`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::input::{Input};
```

## Component Structure

```rust
input {
    // Global html attributes
    class: "dx-input",
    // Children
    {children}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Input` | `Inline props` | `Input` sub-component. |

## Props & API Reference

### `Input`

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
| `onwheel` | `Option<EventHandler<WheelEvent>>` | `None` | — |
| `oncompositionstart` | `Option<EventHandler<CompositionEvent>>` | `None` | — |
| `oncompositionupdate` | `Option<EventHandler<CompositionEvent>>` | `None` | — |
| `oncompositionend` | `Option<EventHandler<CompositionEvent>>` | `None` | — |
| `oncopy` | `Option<EventHandler<ClipboardEvent>>` | `None` | — |
| `oncut` | `Option<EventHandler<ClipboardEvent>>` | `None` | — |

## Styling & Data Attributes

All component parts forward standard HTML `class` and `style` attributes, so you can compose them directly with Tailwind v4 utilities and `@theme inline` tokens (`bg-surface`, `border-border`, `text-foreground`, `text-foreground-muted`).

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
