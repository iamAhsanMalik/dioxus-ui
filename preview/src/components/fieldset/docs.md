Fieldset groups related form controls under an accessible `<fieldset>` and `<legend>`.

> Built on the headless `dioxus_primitives::Fieldset` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add fieldset`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Fieldset;
```

## Component Structure

```rust
Fieldset::Root {
    Fieldset::Legend { "Account Details" }
    // form fields
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Fieldset::Root` | `dioxus_primitives::Fieldset::RootProps` | `Fieldset::Root` sub-component. |
| `Fieldset::Legend` | `dioxus_primitives::Fieldset::LegendProps` | `Fieldset::Legend` sub-component. |

## Props & API Reference

### `Fieldset::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `legend_id` | `ReadSignal<Option<String>>` | `default` | Optional ID for the legend element. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether all fields in this fieldset are disabled. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |

## Accessibility & Keyboard

- **ARIA Roles:** Semantic native HTML roles
- **ARIA Attributes:** `aria-labelledby`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Fieldset`.
