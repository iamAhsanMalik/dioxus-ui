Field wires accessible label, description, and validation error IDs to a form control automatically.

> Built on the headless `dioxus_primitives::Field` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add field`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::field::{Field, FieldLabel, FieldControl, FieldDescription, FieldError};
```

## Component Structure

```rust
Field {
    invalid: true,
    FieldLabel { "Email" }
    FieldControl { placeholder: "you@example.com" }
    FieldDescription { "We never share your email." }
    FieldError { "Please enter a valid email address." }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Field` | `FieldPrimitive::RootProps` | `Field` sub-component. |
| `FieldLabel` | `FieldPrimitive::LabelProps` | `FieldLabel` sub-component. |
| `FieldControl` | `FieldPrimitive::ControlProps` | `FieldControl` sub-component. |
| `FieldDescription` | `FieldPrimitive::DescriptionProps` | `FieldDescription` sub-component. |
| `FieldError` | `FieldPrimitive::ErrorProps` | `FieldError` sub-component. |

## Props & API Reference

### `Field`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `default` | Optional ID applied to the field's control element. |
| `name` | `ReadSignal<Option<String>>` | `default` | Optional field name for form semantics. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the field and its control are disabled. |
| `invalid` | `ReadSignal<bool>` | `default` | Whether the field is currently in an invalid state. |
| `required` | `ReadSignal<bool>` | `default` | Whether the field is required. |

### `FieldControl`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<Option<String>>` | `default` | Controlled value for the input. |
| `default_value` | `String` | `default` | Default uncontrolled value. |
| `r#type` | `String` | `"text"` | Input type attribute (defaults to `"text"`). |
| `placeholder` | `Option<String>` | `default` | Optional placeholder text. |
| `on_value_change` | `Callback<String>` | `default` | Called when the input value changes. |

### `FieldError`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `force_show` | `ReadSignal<bool>` | `default` | Render the error even when `Field::Root` is not marked `invalid`. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-dirty` | State or structural hook `data-dirty` applied by the primitive. |
| `data-disabled` | Present when the control or item is disabled. |
| `data-field` | State or structural hook `data-field` applied by the primitive. |
| `data-invalid` | Present when validation fails or an error state is active. |
| `data-required` | Present when a form field is required. |
| `data-touched` | State or structural hook `data-touched` applied by the primitive. |
| `data-valid` | State or structural hook `data-valid` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="alert"`
- **ARIA Attributes:** `aria-describedby`, `aria-invalid`, `aria-required`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Field`.
