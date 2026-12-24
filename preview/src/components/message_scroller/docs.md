MessageScroller provides a tail-following `role="log"` conversation viewport with unread tracking and a JumpToBottom action.

> Built on the headless `dioxus_primitives::MessageScroller` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add message_scroller`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::MessageScroller;
```

## Component Structure

```rust
MessageScroller::Root {
    item_count: messages.len(),
    unread_count: unread(),
    MessageScroller::Viewport {
        MessageScroller::List { /* messages */ }
    }
    MessageScroller::JumpToBottom {}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `MessageScroller::Root` | `dioxus_primitives::MessageScroller::RootProps` | `MessageScroller::Root` sub-component. |
| `MessageScroller::Viewport` | `dioxus_primitives::MessageScroller::ViewportProps` | `MessageScroller::Viewport` sub-component. |
| `MessageScroller::List` | `dioxus_primitives::MessageScroller::ListProps` | `MessageScroller::List` sub-component. |
| `MessageScroller::JumpToBottom` | `dioxus_primitives::MessageScroller::JumpToBottomProps` | `MessageScroller::JumpToBottom` sub-component. |

## Props & API Reference

### `MessageScroller::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `auto_follow` | `ReadSignal<bool>` | `true` | Automatically follow new messages when pinned to the bottom. Defaults to `true`. |
| `unread_count` | `ReadSignal<usize>` | `default` | Number of unseen messages below the current scroll position. |
| `item_count` | `ReadSignal<usize>` | `default` | Reactive item count or version token; when it changes while `auto_follow` and pinned are active, the viewport smoothly pins to the bottom. |
| `follow_threshold` | `f64` | `DEFAULT_FOLLOW_THRESHOLD_PX` | Distance in pixels from the bottom edge considered pinned. |
| `on_pinned_change` | `Callback<bool>` | `default` | Callback invoked when the pinned-to-bottom state changes. |
| `on_jump_to_bottom` | `Callback<()>` | `default` | Callback invoked when the user activates `JumpToBottom`. |

### `MessageScroller::Viewport`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Conversation messages"` | Accessible label for the message log viewport. |

### `MessageScroller::JumpToBottom`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `always_visible` | `bool` | `default` | Show the button even when already pinned to the bottom. Defaults to `false`. |
| `onclick` | `Callback<MouseEvent>` | `default` | Optional click handler run alongside scrolling to the bottom. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-has-unread` | State or structural hook `data-has-unread` applied by the primitive. |
| `data-message-scroller` | State or structural hook `data-message-scroller` applied by the primitive. |
| `data-message-scroller-jump` | State or structural hook `data-message-scroller-jump` applied by the primitive. |
| `data-message-scroller-list` | State or structural hook `data-message-scroller-list` applied by the primitive. |
| `data-message-scroller-viewport` | State or structural hook `data-message-scroller-viewport` applied by the primitive. |
| `data-pinned` | Present on pinned/sticky columns in DataGrid. |
| `data-unread` | State or structural hook `data-unread` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="log"`
- **ARIA Attributes:** `aria-label`, `aria-live`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::MessageScroller`.
