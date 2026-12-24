Alerts display concise status messages with semantic ARIA roles (`status` or `alert`).

> Built on the headless `dioxus_primitives::Alert` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add alert`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Alert;
use dioxus_components::alert::AlertVariant;
```

## Component Structure

```rust
Alert::Root {
    variant: AlertVariant::Success,
    Alert::Title { "Deployment complete" }
    Alert::Description { "Your changes are live in production." }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Alert::Root` | `dioxus_primitives::Alert::RootProps` | `Alert::Root` sub-component. |
| `Alert::Title` | `dioxus_primitives::Alert::TitleProps` | `Alert::Title` sub-component. |
| `Alert::Description` | `dioxus_primitives::Alert::DescriptionProps` | `Alert::Description` sub-component. |

## Props & API Reference

### `Alert::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `variant` | `ReadSignal<AlertVariant>` | `default` | Semantic severity variant. |
| `role` | `Option<&'static str>` | `default` | Explicit ARIA role override (`"alert"` or `"status"`). Defaults based on `variant`. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `AlertVariant` | `Default`, `Info`, `Success`, `Warning`, `Destructive` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-alert` | State or structural hook `data-alert` applied by the primitive. |
| `data-variant` | Semantic visual variant (`default`, `primary`, `secondary`, `destructive`, `outline`, etc.). |

## Accessibility & Keyboard

- **ARIA Roles:** Semantic native HTML roles
- **ARIA Attributes:** `aria-describedby`, `aria-labelledby`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Alert`.
