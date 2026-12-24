Marker renders inline citation pills, highlights, and semantic status badges inside AI responses.

> Built on the headless `dioxus_primitives::Marker` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add marker`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Marker;
use dioxus_components::marker::MarkerVariant;
```

## Component Structure

```rust
Marker::Root {
    variant: MarkerVariant::Citation,
    index: Some(1),
    interactive: true,
    Marker::Badge { "1" }
    Marker::Label { "dioxus.dev" }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Marker::Root` | `dioxus_primitives::Marker::RootProps` | `Marker::Root` sub-component. |
| `Marker::Icon` | `dioxus_primitives::Marker::IconProps` | `Marker::Icon` sub-component. |
| `Marker::Label` | `dioxus_primitives::Marker::LabelProps` | `Marker::Label` sub-component. |
| `Marker::Badge` | `dioxus_primitives::Marker::BadgeProps` | `Marker::Badge` sub-component. |

## Props & API Reference

### `Marker::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `variant` | `ReadSignal<MarkerVariant>` | `default` | Semantic style variant. Defaults to `MarkerVariant::Citation`. |
| `index` | `Option<usize>` | `default` | Optional citation or sequence index (exposed as `data-index`). |
| `interactive` | `bool` | `default` | Whether clicking the marker triggers an interactive action (renders a `<button>`). |
| `aria_label` | `Option<String>` | `default` | Optional accessible label. |
| `onclick` | `Callback<MouseEvent>` | `default` | Click callback invoked when `interactive` is `true` or when clicked. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `MarkerVariant` | `Citation`, `Highlight`, `Info`, `Success`, `Warning`, `Error` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-index` | State or structural hook `data-index` applied by the primitive. |
| `data-interactive` | State or structural hook `data-interactive` applied by the primitive. |
| `data-marker-badge` | State or structural hook `data-marker-badge` applied by the primitive. |
| `data-marker-icon` | State or structural hook `data-marker-icon` applied by the primitive. |
| `data-marker-label` | State or structural hook `data-marker-label` applied by the primitive. |
| `data-marker-root` | State or structural hook `data-marker-root` applied by the primitive. |
| `data-variant` | Semantic visual variant (`default`, `primary`, `secondary`, `destructive`, `outline`, etc.). |

## Accessibility & Keyboard

- **ARIA Roles:** Semantic native HTML roles
- **ARIA Attributes:** `aria-hidden`, `aria-label`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Marker`.
