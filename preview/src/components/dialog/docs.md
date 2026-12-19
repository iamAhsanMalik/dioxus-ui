The dialog component can be used to display additional information or actions related to an item. It is a simple modal dialog that can be opened and closed by the user.

> Built on the headless `dioxus_primitives::Dialog` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add dialog`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::dialog::{Dialog, DialogTitle, DialogDescription};
```

## Component Structure

```rust
// The dialog component must wrap all dialog elements.
Dialog {
    // The open prop determines if the dialog is currently open or closed.
    open: open(),
    // The dialog title defines the heading of the dialog.
    DialogTitle {
        "Item information"
    }
    // The dialog description provides additional information about the dialog.
    DialogDescription {
        "Here is some additional information about the item."
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Dialog` | `DialogProps` | `Dialog` sub-component. |
| `DialogTitle` | `Dialog::TitleProps` | `DialogTitle` sub-component. |
| `DialogDescription` | `Dialog::DescriptionProps` | `DialogDescription` sub-component. |

## Props & API Reference

### `Dialog`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `default` | — |
| `is_modal` | `ReadSignal<bool>` | `true` | — |
| `open` | `ReadSignal<Option<bool>>` | `default` | — |
| `default_open` | `bool` | `default` | — |
| `on_open_change` | `Callback<bool>` | `default` | — |

### `DialogTitle`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `None` | The ID of the dialog title element. |

### `DialogDescription`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `None` | The ID of the dialog description element. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-closed` | Present while the overlay or popup is closed or exiting. |
| `data-disabled` | Present when the control or item is disabled. |
| `data-open` | Present when the disclosure, overlay, or popup is open. |
| `data-popup-open` | Present on a trigger while its associated popup is open. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="dialog"`, `role="presentation"`
- **ARIA Attributes:** `aria-describedby`, `aria-expanded`, `aria-haspopup`, `aria-hidden`, `aria-labelledby`, `aria-modal`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Dialog`.
