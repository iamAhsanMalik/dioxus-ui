Form provides accessible compound primitives (`Form::Root`, `Form::Field`, `Form::Message`, and `Form::Actions`) for building validated single-page forms, authentication flows, settings panels, and multi-step wizards with zero `document::eval`.

> Built on the headless `dioxus_primitives::Form` primitive. Compose cleanly with `Fieldset::*`, `Input`, `Textarea`, `Checkbox`, `Switch`, and `Button` while staying synced with light/dark mode and accent themes.

## Import

Install via the CLI (`dx components add form`) and import the compound namespace:

```rust
use dioxus::prelude::*;
use dioxus_components::{Fieldset, Form};
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::input::Input;
use dioxus_components::label::Label;
```

## Component Structure

```rust
Form::Root {
    novalidate: true,
    onsubmit: move |evt: FormEvent| {
        evt.prevent_default();
        // validate signals and submit
    },
    Form::Field { invalid: email_error().is_some(),
        Label { html_for: "work-email", "Work email" }
        Input {
            id: "work-email",
            r#type: "email",
            value: email,
            oninput: move |e: FormEvent| email.set(e.value()),
        }
        if let Some(msg) = email_error() {
            Form::Message { error: true, "{msg}" }
        } else {
            Form::Message { "We'll send your setup invite here." }
        }
    }
    Form::Actions {
        Button { r#type: "submit", "Create workspace" }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Form::Root` | `Form::RootProps` | Semantic `<form>` wrapper supporting `novalidate` and `onsubmit`. |
| `Form::Field` | `Form::FieldProps` | Field container propagating `data-invalid` when `invalid: true`. |
| `Form::Message` | `Form::MessageProps` | Helper text or validation error (`role="alert"` when `error: true`). |
| `Form::Actions` | `Form::ActionsProps` | Right-aligned action bar for Reset, Cancel, and Submit buttons. |

## Props & API Reference

### `Form::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `novalidate` | `bool` | `false` | Disables native browser validation popups so custom Rust validation renders inline via `Form::Message`. |
| `onsubmit` | `EventHandler<FormEvent>` | `default` | Form submission handler (call `evt.prevent_default()` for SPA validation). |

### `Form::Field`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `invalid` | `bool` | `false` | Marks the field container with `data-invalid="true"` for error styling. |

### `Form::Message`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `error` | `bool` | `false` | Renders the message with error styling and `role="alert"` for screen readers. |

## Included Examples

- **Main (`Workspace Setup`)**: Focused email & workspace creation form with `novalidate`, inline error alert, and reset button.
- **Auth (`Sign-Up & Sign-In`)**: Dual-mode authentication form featuring multi-rule validation (name, email, password strength meter, password confirmation, and required Terms `Checkbox`).
- **Settings (`Profile & Notifications`)**: Composes `Fieldset::Root`, `Textarea` with character counter, role selector, and `Switch` toggles with live dirty-state detection (`Unsaved changes` badge + `Discard` / `Save changes`).
- **Multi-Step (`Onboarding Wizard`)**: 3-step guided workflow (`Account` → `Team & Plan` → `Review`) with per-step validation and final confirmation state.

## Styling & Data Attributes

| Attribute | Description |
| :--- | :--- |
| `data-invalid` | Present on `Form::Field` when `invalid: true`. |
| `data-error` | Present on `Form::Message` when `error: true`. |

## Accessibility & Keyboard

- Use `novalidate: true` on `Form::Root` when rendering custom validation via `Form::Message { error: true, ... }` so screen readers announce errors via `role="alert"` without conflicting browser tooltips.
- Always pair every `Input` or `Textarea` with a matching `Label { html_for: "..." }`.
