The AlertDialog primitive provides an accessible, composable modal dialog for critical user confirmations (such as destructive actions).

> Built on the headless `dioxus_primitives::AlertDialog` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add alert_dialog`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::AlertDialog;
```

## Component Structure

```rust
let mut open = use_signal(|| false);
rsx! {
    button { onclick: move |_| open.set(true), type: "button", "Show Alert Dialog" }
    AlertDialog::Root { open: open(), on_open_change: move |v| open.set(v),
        AlertDialog::Title { "Title" }
        AlertDialog::Description { "Description" }
        AlertDialog::Actions {
            AlertDialog::Cancel { "Cancel" }
            AlertDialog::Action { on_click: move |_| { /* destructive action */ }, "Confirm" }
        }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `AlertDialog::Root` | `AlertDialog::RootProps` | `AlertDialog::Root` sub-component. |
| `AlertDialog::Title` | `AlertDialog::TitleProps` | `AlertDialog::Title` sub-component. |
| `AlertDialog::Description` | `AlertDialog::DescriptionProps` | `AlertDialog::Description` sub-component. |
| `AlertDialog::Actions` | `AlertDialog::ActionsProps` | `AlertDialog::Actions` sub-component. |
| `AlertDialog::Cancel` | `AlertDialog::CloseProps` | `AlertDialog::Cancel` sub-component. |
| `AlertDialog::Action` | `AlertDialog::ActionProps` | `AlertDialog::Action` sub-component. |

## Props & API Reference

### `AlertDialog::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `None` | The id of the alert dialog root element. If not provided, a unique id will be generated. |
| `default_open` | `bool` | `default` | Whether the alert dialog should be open by default. This is only used if the `open` signal is not provided. |
| `open` | `ReadSignal<Option<bool>>` | `default` | The open state of the alert dialog. If this is provided, it will be used to control the open state of the dialog. |
| `on_open_change` | `Callback<bool>` | `default` | Callback to handle changes in the open state of the dialog. |

### `AlertDialog::Cancel`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `on_click` | `Option<EventHandler<MouseEvent>>` | `default` | The click event handler for the cancel button. |

### `AlertDialog::Action`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `on_click` | `Option<EventHandler<MouseEvent>>` | `default` | The click event handler for the action button. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-closed` | Present while the overlay or popup is closed or exiting. |
| `data-open` | Present when the disclosure, overlay, or popup is open. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="alertdialog"`
- **ARIA Attributes:** `aria-describedby`, `aria-labelledby`, `aria-modal`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::AlertDialog`.
