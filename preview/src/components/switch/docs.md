The Switch component allows users to toggle between two states, such as on and off.

> Built on the headless `dioxus_primitives::Switch` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add switch`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::switch::{Switch};
```

## Component Structure

```rust
// The Switch component includes the switch thumb.
Switch {
    // The current state of the switch, true for on and false for off.
    checked: true,
    // Callback function triggered when the switch state changes.
    on_checked_change: |checked: bool| {
        // Handle the change in switch state.
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Switch` | `Switch::RootProps` | `Switch` sub-component. |

## Props & API Reference

### `Switch`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `checked` | `ReadSignal<Option<bool>>` | `None` | The controlled checked state of the switch. |
| `default_checked` | `bool` | `false` | The default checked state when uncontrolled. |
| `disabled` | `ReadSignal<bool>` | `false` | Whether the switch is disabled. |
| `required` | `ReadSignal<bool>` | `default` | Whether the switch is required in a form. |
| `name` | `ReadSignal<String>` | `default` | The name attribute for form submission. |
| `value` | `ReadSignal<String>` | `"on"` | The value attribute for form submission. |
| `on_checked_change` | `Callback<bool>` | `default` | Callback fired when the checked state changes. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-checked` | Present when a toggleable control is checked or pressed. |
| `data-disabled` | Present when the control or item is disabled. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |
| `data-unchecked` | State or structural hook `data-unchecked` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="switch"`
- **ARIA Attributes:** `aria-checked`, `aria-hidden`, `aria-label`, `aria-required`

| Key | Action |
| :--- | :--- |
| `Enter` | Activates the focused control, selects the highlighted item, or commits inline edits. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Switch`.
