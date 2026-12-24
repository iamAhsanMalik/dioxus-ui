Message structures AI and human conversation turns with semantic roles, delivery/streaming states, and action toolbars.

> Built on the headless `dioxus_primitives::Message` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add message`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Message;
use dioxus_components::message::{MessageRole, MessageStatus};
```

## Component Structure

```rust
Message::Root {
    role: MessageRole::Assistant,
    status: MessageStatus::Sent,
    Message::Header {
        Message::Author { "Gemini" }
        Message::Timestamp { "10:42 AM" }
    }
    Message::Content { "Ready to ship." }
    Message::Actions {
        Message::Action { "Copy" }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Message::Root` | `dioxus_primitives::Message::RootProps` | `Message::Root` sub-component. |
| `Message::Header` | `dioxus_primitives::Message::HeaderProps` | `Message::Header` sub-component. |
| `Message::Author` | `dioxus_primitives::Message::AuthorProps` | `Message::Author` sub-component. |
| `Message::Timestamp` | `dioxus_primitives::Message::TimestampProps` | `Message::Timestamp` sub-component. |
| `Message::Content` | `dioxus_primitives::Message::ContentProps` | `Message::Content` sub-component. |
| `Message::Actions` | `dioxus_primitives::Message::ActionsProps` | `Message::Actions` sub-component. |
| `Message::Action` | `dioxus_primitives::Message::ActionProps` | `Message::Action` sub-component. |

## Props & API Reference

### `Message::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `role` | `ReadSignal<MessageRole>` | `default` | Author role (`User`, `Assistant`, `System`, `Tool`). |
| `status` | `ReadSignal<MessageStatus>` | `default` | Delivery/streaming status. |

### `Message::Timestamp`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `datetime` | `Option<String>` | `default` | Optional ISO-8601 `datetime` attribute value. |

### `Message::Actions`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Message actions"` | Accessible label for the action toolbar. |

### `Message::Action`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `disabled` | `ReadSignal<bool>` | `default` | Whether this action button is disabled. |
| `aria_label` | `Option<String>` | `default` | Optional accessible label. |
| `onclick` | `Callback<MouseEvent>` | `default` | Click callback. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `MessageRole` | `User`, `Assistant`, `System`, `Tool` |
| `MessageStatus` | `Sending`, `Streaming`, `Sent`, `Error` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-message-action` | State or structural hook `data-message-action` applied by the primitive. |
| `data-message-actions` | State or structural hook `data-message-actions` applied by the primitive. |
| `data-message-author` | State or structural hook `data-message-author` applied by the primitive. |
| `data-message-content` | State or structural hook `data-message-content` applied by the primitive. |
| `data-message-header` | State or structural hook `data-message-header` applied by the primitive. |
| `data-message-root` | State or structural hook `data-message-root` applied by the primitive. |
| `data-message-timestamp` | State or structural hook `data-message-timestamp` applied by the primitive. |
| `data-role` | Semantic actor role (e.g. `user`, `assistant`, `system`). |
| `data-status` | Delivery, upload, or media load status (`loading`, `loaded`, `error`, `sent`). |
| `data-streaming` | State or structural hook `data-streaming` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="toolbar"`
- **ARIA Attributes:** `aria-busy`, `aria-label`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Message`.
