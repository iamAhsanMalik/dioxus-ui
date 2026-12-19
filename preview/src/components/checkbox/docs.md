The Checkbox component is used to create an accessible checkbox input.

> Built on the headless `dioxus_primitives::Checkbox` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add checkbox`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::checkbox::{Checkbox};
```

## Component Structure

```rust
// The checkbox component creates a checkbox button
Checkbox {
    // The checkbox indicator is a child component which will only be visible when the checkbox is checked.
    CheckboxIndicator {
        // The content of the checkbox indicator, typically an icon or image.
        {children}
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Checkbox` | `Checkbox::RootProps` | `Checkbox` sub-component. |

## Props & API Reference

### `Checkbox`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `checked` | `ReadSignal<Option<CheckboxState>>` | `None` | The controlled state of the checkbox. |
| `default_checked` | `CheckboxState` | `CheckboxState::Unchecked` | The default state of the checkbox when it is not controlled. |
| `required` | `ReadSignal<bool>` | `default` | Whether the checkbox is required in a form. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the checkbox is disabled. |
| `name` | `ReadSignal<String>` | `default` | The name of the checkbox, used in forms. |
| `value` | `ReadSignal<String>` | `"on"` | The value of the checkbox, which can be used in forms. |
| `on_checked_change` | `Callback<CheckboxState>` | `default` | Callback that is called when the checked state changes. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `CheckboxState` | `Checked`, `Indeterminate`, `Unchecked` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-checked` | Present when a toggleable control is checked or pressed. |
| `data-disabled` | Present when the control or item is disabled. |
| `data-indeterminate` | State or structural hook `data-indeterminate` applied by the primitive. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |
| `data-unchecked` | State or structural hook `data-unchecked` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="checkbox"`
- **ARIA Attributes:** `aria-checked`, `aria-hidden`, `aria-label`, `aria-required`

| Key | Action |
| :--- | :--- |
| `Enter` | Activates the focused control, selects the highlighted item, or commits inline edits. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Checkbox`.
