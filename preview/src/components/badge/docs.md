The Badge is a component designed to display small, distinct labels that help highlight important content or status indicators. Perfect for use cases like notifications, status labels, or categorization.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add badge`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Badge;
use dioxus_components::badge::{VerifiedIcon, BadgeVariant};
```

## Component Structure

```rust
Badge::Root {
    {children}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Badge::Root` | `BadgeProps` | `Badge::Root` sub-component. |
| `VerifiedIcon` | `Inline props` | `VerifiedIcon` sub-component. |

## Props & API Reference

### `Badge::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `variant` | `BadgeVariant` | `default` | — |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `BadgeVariant` | `Primary`, `Secondary`, `Destructive`, `Outline` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-style` | Visual style variant hook used by CSS modules and Tailwind selectors. |

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
