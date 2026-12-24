NumberField provides an accessible numeric spinbutton with increment/decrement steppers, min/max clamping, and keyboard arrow controls.

> Built on the headless `dioxus_primitives::NumberField` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add number_field`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::NumberField;
```

## Component Structure

```rust
NumberField::Root {
    default_value: Some(5.0),
    min: Some(0.0),
    max: Some(10.0),
    step: 1.0,
    NumberField::Group {
        NumberField::Decrement { "-" }
        NumberField::Input {}
        NumberField::Increment { "+" }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `NumberField::Root` | `dioxus_primitives::NumberField::RootProps` | `NumberField::Root` sub-component. |
| `NumberField::Group` | `dioxus_primitives::NumberField::GroupProps` | `NumberField::Group` sub-component. |
| `NumberField::Input` | `dioxus_primitives::NumberField::InputProps` | `NumberField::Input` sub-component. |
| `NumberField::Decrement` | `dioxus_primitives::NumberField::DecrementProps` | `NumberField::Decrement` sub-component. |
| `NumberField::Increment` | `dioxus_primitives::NumberField::IncrementProps` | `NumberField::Increment` sub-component. |

## Props & API Reference

### `NumberField::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `default` | Optional ID for the numeric input element. |
| `value` | `ReadSignal<Option<Option<f64>>>` | `default` | Controlled numeric value. |
| `default_value` | `Option<f64>` | `default` | Default uncontrolled numeric value. |
| `on_value_change` | `Callback<Option<f64>>` | `default` | Called whenever the numeric value changes. |
| `min` | `ReadSignal<Option<f64>>` | `default` | Minimum allowed value. |
| `max` | `ReadSignal<Option<f64>>` | `default` | Maximum allowed value. |
| `step` | `ReadSignal<f64>` | `1.0` | Step delta for ArrowUp/Down and Increment/Decrement buttons (defaults to `1.0`). |
| `large_step` | `ReadSignal<f64>` | `10.0` | Larger step delta for PageUp/PageDown (defaults to `10.0`). |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the number field is disabled. |
| `read_only` | `ReadSignal<bool>` | `default` | Whether the number field is read-only. |

### `NumberField::Input`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `placeholder` | `Option<String>` | `default` | Optional placeholder when empty. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-number-field` | State or structural hook `data-number-field` applied by the primitive. |
| `data-readonly` | Present when the control is read-only. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="group"`, `role="spinbutton"`
- **ARIA Attributes:** `aria-disabled`, `aria-label`, `aria-readonly`, `aria-valuemax`, `aria-valuemin`, `aria-valuenow`

| Key | Action |
| :--- | :--- |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `Home` | Jumps focus to the first item or minimum bound. |
| `End` | Jumps focus to the last item or maximum bound. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::NumberField`.
