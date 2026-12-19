The AspectRatio component is used to maintain a specific aspect ratio for its children. This is particularly useful for responsive designs where you want to ensure that an element retains its proportions regardless of the screen size.

> Built on the headless `dioxus_primitives::AspectRatio` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add aspect_ratio`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::aspect_ratio::{AspectRatio};
```

## Component Structure

```rust
AspectRatio {
    // The aspect ratio to maintain (width / height)
    ratio: 4. / 3.,
    // The children of the AspectRatio component will be rendered within it.
    {children}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `AspectRatio` | `dioxus_primitives::AspectRatio::RootProps` | `AspectRatio` sub-component. |

## Props & API Reference

### `AspectRatio`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `ratio` | `f64` | `1.0` | The desired ratio. E.g. 16.0 / 9.0 |

## Styling & Data Attributes

All component parts forward standard HTML `class` and `style` attributes, so you can compose them directly with Tailwind v4 utilities and `@theme inline` tokens (`bg-surface`, `border-border`, `text-foreground`, `text-foreground-muted`).

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::AspectRatio`.
