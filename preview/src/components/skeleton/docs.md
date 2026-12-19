The Skeleton component is used to display a placeholder preview of content before the data gets loaded. This helps improve perceived performance and provides users with a visual indication that content is being loaded.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add skeleton`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::skeleton::{Skeleton};
```

## Component Structure

```rust
Skeleton {
    // Accepts all GlobalAttributes, commonly used with style for sizing
    style: "width: 15rem; height: 1rem;",
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Skeleton` | `Inline props` | `Skeleton` sub-component. |

## Props & API Reference

### `Skeleton`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `attributes` | `Vec<Attribute>` | `[]` | Standard HTML `GlobalAttributes` (`class`, `style`, `id`) merged with the `.dx-skeleton` class and `aria-hidden="true"`. |

## Styling & Data Attributes

All component parts forward standard HTML `class` and `style` attributes, so you can compose them directly with Tailwind v4 utilities and `@theme inline` tokens (`bg-surface`, `border-border`, `text-foreground`, `text-foreground-muted`).

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
