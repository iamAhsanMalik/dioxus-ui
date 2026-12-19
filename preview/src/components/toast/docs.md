The Toast component is used to display brief messages to the user, typically for notifications or alerts. The toast messages can be focused with the keyboard with the `f6` key.

> Built on the headless `dioxus_primitives::Toast` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add toast`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::toast::{ToastProvider};
```

## Component Structure

```rust
// The Toast provider provides the toast context to its children and handler rendering any toasts that are sent.
ToastProvider {
    // Any child component can consume the toast context and send a toast to be rendered.
    button {
        onclick: |event: MouseEvent| {
            // Consume the toast context to send a toast.
            let toast_api = consume_toast();
            toast_api
                .error(
                    "Critical Error".to_string(),
                    ToastOptions::new()
                        .description("Some info you need")
                        .duration(Duration::from_secs(60))
                        .permanent(false),
                );
        },
        "Show Toast"
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `ToastProvider` | `Inline props` | `ToastProvider` sub-component. |

## Props & API Reference

### `Provider`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `default_duration` | `ReadSignal<Option<Duration>>` | `Some(Duration::from_secs(5))` | The default duration for non-permanent toasts. Defaults to 5 seconds |
| `max_toasts` | `ReadSignal<usize>` | `10` | The maximum number of toasts to display at once. Defaults to 10. |
| `render_toast` | `Callback<RootProps, Element>` | `Callback::new(\|props: RootProps\| rsx! { Root { ..props } })` | The callback to render a toast. Defaults to rendering the `Root` component. |

### `Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `usize` | `required` | The unique identifier for the toast. |
| `index` | `usize` | `required` | The index of the toast in the list. |
| `title` | `String` | `required` | The title of the toast. |
| `description` | `Option<String>` | `None` | An optional description for the toast. |
| `toast_type` | `ToastType` | `required` | The type of toast. |
| `on_close` | `Callback<MouseEvent>` | `None` | Callback to handle the close action of the toast. |
| `permanent` | `bool` | `false` | Whether the toast is permanent (not auto-dismissed). |
| `duration` | `Option<Duration>` | `None` | The duration for which the toast is displayed. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `ToastType` | `Success`, `Error`, `Warning`, `Info` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-permanent` | State or structural hook `data-permanent` applied by the primitive. |
| `data-toast-even` | State or structural hook `data-toast-even` applied by the primitive. |
| `data-toast-odd` | State or structural hook `data-toast-odd` applied by the primitive. |
| `data-top` | State or structural hook `data-top` applied by the primitive. |
| `data-type` | State or structural hook `data-type` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="alert"`, `role="alertdialog"`, `role="region"`
- **ARIA Attributes:** `aria-atomic`, `aria-describedby`, `aria-label`, `aria-labelledby`, `aria-modal`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Toast`.
