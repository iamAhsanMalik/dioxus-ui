The button element is used to trigger actions or events in a user interface.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add button`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant, ButtonSize};
```

## Component Structure

```rust
button {
    // Global html attributes
    class: "dx-button",
    "data-style": "outline",
    "data-size": "default",
    // Children
    {children}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Button` | `Inline props` | `Button` sub-component. |

## Props & API Reference

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `ButtonVariant` | `Primary`, `Secondary`, `Destructive`, `Outline`, `Ghost`, `Link` |
| `ButtonSize` | `Xs`, `Sm`, `Default`, `Lg`, `Icon`, `IconXs`, `IconSm`, `IconLg` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-size` | Size scale hook (`sm`, `md`, `lg`). |
| `data-style` | Visual style variant hook used by CSS modules and Tailwind selectors. |

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
