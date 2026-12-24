Rating provides an accessible `radiogroup` star rating input with click and keyboard arrow navigation.

> Built on the headless `dioxus_primitives::Rating` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add rating`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Rating;
```

## Component Structure

```rust
Rating::Root {
    default_value: 3.0,
    Rating::Item { value: 1.0 }
    Rating::Item { value: 2.0 }
    Rating::Item { value: 3.0 }
    Rating::Item { value: 4.0 }
    Rating::Item { value: 5.0 }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Rating::Root` | `dioxus_primitives::Rating::RootProps` | `Rating::Root` sub-component. |
| `Rating::Item` | `dioxus_primitives::Rating::ItemProps` | `Rating::Item` sub-component. |

## Props & API Reference

### `Rating::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `max` | `usize` | `5` | Maximum rating score (number of items). Defaults to `5`. |
| `value` | `ReadSignal<Option<f64>>` | `default` | Controlled rating value. |
| `default_value` | `f64` | `0.0` | Initial rating value when uncontrolled. |
| `on_value_change` | `Callback<f64>` | `default` | Callback invoked whenever the rating value changes. |
| `step` | `f64` | `1.0` | Increment step (`1.0` for whole stars, `0.5` for half stars). |
| `read_only` | `ReadSignal<bool>` | `default` | Prevent user interaction while keeping focusable display. |
| `disabled` | `ReadSignal<bool>` | `default` | Disable the rating control. |
| `aria_label` | `String` | `"Rating"` | Accessible label for the rating group. |

### `Rating::Item`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `f64` | `required` | Numeric score represented by this item (typically `1.0..=max`). |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-filled` | State or structural hook `data-filled` applied by the primitive. |
| `data-half` | State or structural hook `data-half` applied by the primitive. |
| `data-highlighted` | Present on the currently highlighted or keyboard-focused option. |
| `data-rating-item` | State or structural hook `data-rating-item` applied by the primitive. |
| `data-rating-root` | State or structural hook `data-rating-root` applied by the primitive. |
| `data-readonly` | Present when the control is read-only. |
| `data-value` | State or structural hook `data-value` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="radio"`, `role="radiogroup"`
- **ARIA Attributes:** `aria-checked`, `aria-disabled`, `aria-label`, `aria-readonly`

| Key | Action |
| :--- | :--- |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `ArrowRight` | Moves focus right, expands branches, or increments numeric controls. |
| `ArrowLeft` | Moves focus left, collapses branches, or decrements numeric controls. |
| `Home` | Jumps focus to the first item or minimum bound. |
| `End` | Jumps focus to the last item or maximum bound. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Rating`.
