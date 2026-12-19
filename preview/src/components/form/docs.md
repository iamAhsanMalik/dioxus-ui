A styled, accessible form container for collecting and validating user input with native `<form>` semantics.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add form`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::form::{Form, FormField, FormActions, FormMessage};
```

## Component Structure

```rust
rsx! {
    Form {
        onsubmit: move |evt| {
            // Handle form submission
        },
        FormField {
            label { r#for: "email", "Email" }
            input { id: "email", r#type: "email" }
            FormMessage { "We'll never share your email." }
        }
        FormActions {
            button { r#type: "submit", "Submit" }
        }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Form` | `FormProps` | Accessible styled `<form>` container. |
| `FormField` | `FormFieldProps` | Layout wrapper for a single form control and its label/message. |
| `FormActions` | `FormActionsProps` | Aligned action row for form submit and secondary buttons. |
| `FormMessage` | `FormMessageProps` | Helper or validation message displayed inside a `Form` or `FormField`. |

## Props & API Reference

### `Form`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `novalidate` | `ReadSignal<bool>` | `default` | Disable native browser constraint validation when using custom validation. |
| `onsubmit` | `EventHandler<FormEvent>` | `default` | Optional form-level submit handler. |

### `FormField`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `invalid` | `ReadSignal<bool>` | `default` | Marks the field group as invalid for styling hooks. |

### `FormMessage`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `error` | `ReadSignal<bool>` | `default` | When `true`, styles the message as an error and announces it via `role="alert"`. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-error` | Present when the field or media element is in an error state. |
| `data-invalid` | Present when validation fails or an error state is active. |

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
