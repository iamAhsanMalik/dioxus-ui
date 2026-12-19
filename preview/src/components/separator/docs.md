The Separator component is a simple horizontal or vertical line that can be used to visually separate content in your application.

> Built on the headless `dioxus_primitives::Separator` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add separator`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::separator::{Separator};
```

## Component Structure

```rust
// The Separator component can be oriented horizontally or vertically.
Separator {
    // The orientation of the separator line. true for horizontal, false for vertical.
    horizontal: true,
    // The decorative property controls if the separator is decorative and should not be visible to screen readers.
    decorative: false,
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Separator` | `Separator::RootProps` | `Separator` sub-component. |

## Props & API Reference

### `Separator`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `horizontal` | `bool` | `true` | Horizontal if true, vertical if false. |
| `decorative` | `bool` | `false` | If the separator is decorative and should not be classified as a separator to the ARIA standard. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-orientation` | Layout orientation (`horizontal` or `vertical`). |

## Accessibility & Keyboard

- **ARIA Roles:** Semantic native HTML roles
- **ARIA Attributes:** `aria-orientation`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Separator`.
