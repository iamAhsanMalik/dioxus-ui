A styled, accessible form container for collecting and validating user input with native `<form>` semantics.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add form`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Form;
```

## Component Structure

```rust
rsx! {
    Form::Root {
        onsubmit: move |evt| {
            // Handle form submission
        },
        Form::Field {
            label { r#for: "email", "Email" }
            input { id: "email", r#type: "email" }
            Form::Message { "We'll never share your email." }
        }
        Form::Actions {
            button { r#type: "submit", "Submit" }
        }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Form::Root` | `FormProps` | Accessible styled `<form>` container. |
| `Form::Field` | `FormFieldProps` | Layout wrapper for a single form control and its label/message. |
| `Form::Actions` | `FormActionsProps` | Aligned action row for form submit and secondary buttons. |
| `Form::Message` | `FormMessageProps` | Helper or validation message displayed inside a `Form` or `FormField`. |

## Props & API Reference

### `Form::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `novalidate` | `ReadSignal<bool>` | `default` | Disable native browser constraint validation when using custom validation. |
| `onsubmit` | `EventHandler<FormEvent>` | `default` | Optional form-level submit handler. |

### `Form::Field`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `invalid` | `ReadSignal<bool>` | `default` | Marks the field group as invalid for styling hooks. |

### `Form::Message`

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
