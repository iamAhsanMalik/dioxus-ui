The Select component is used to create a dropdown menu that allows users to select one or more options from the select groups.

> Built on the headless `dioxus_primitives::Select` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add select`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::select::{SelectGroup, Select, SelectMulti, SelectGroupLabel, SelectOption};
```

## Component Structure

```rust
Select::<String> {
    value: "option1",
    on_value_change: |value: String| {
        // Handle the change in selected value.
    },
    SelectGroup {
        SelectGroupLabel { "Group A" }
        SelectOption::<String> {
            index: 0,
            value: "option1",
            "Option 1"
        }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `SelectGroup` | `Select::GroupProps` | `SelectGroup` sub-component. |
| `Select` | `Select::RootProps` | `Select` sub-component. |
| `SelectMulti` | `Select::MultiProps` | `SelectMulti` sub-component. |
| `SelectGroupLabel` | `Select::GroupLabelProps` | `SelectGroupLabel` sub-component. |
| `SelectOption` | `Select::ItemProps` | `SelectOption` sub-component. |

## Props & API Reference

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `KeyboardLayout` | `Qwerty`, `ColemakDH`, `Colemak`, `Dvorak`, `Workman`, `Azerty`, `Qwertz`, `Unknown` |

## Styling & Data Attributes

All component parts forward standard HTML `class` and `style` attributes, so you can compose them directly with Tailwind v4 utilities and `@theme inline` tokens (`bg-surface`, `border-border`, `text-foreground`, `text-foreground-muted`).

## Accessibility & Keyboard

- **ARIA Roles:** Semantic native HTML roles
- **ARIA Attributes:** `aria-label`, `aria-roledescription`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Select`.
