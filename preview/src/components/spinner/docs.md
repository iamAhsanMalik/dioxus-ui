Spinner renders an accessible `role="status"` loading indicator with screen-reader text.

> Built on the headless `dioxus_primitives::Spinner` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add spinner`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::spinner::{Spinner, SpinnerSize};
```

## Component Structure

```rust
Spinner { size: SpinnerSize::Md, label: "Loading..." }
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Spinner` | `SpinnerProps` | `Spinner` sub-component. |

## Props & API Reference

### `Spinner`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `label` | `String` | `"Loading"` | Accessible loading status label. |
| `size` | `SpinnerSize` | `default` | Visual size preset. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `SpinnerSize` | `Sm`, `Md`, `Lg` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-size` | Size scale hook (`sm`, `md`, `lg`). |
| `data-spinner` | State or structural hook `data-spinner` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="status"`
- **ARIA Attributes:** `aria-label`, `aria-live`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Spinner`.
