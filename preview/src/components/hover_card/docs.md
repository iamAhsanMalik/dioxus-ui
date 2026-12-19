The HoverCard component can be used to display additional information when a user hovers over an element. It is useful for showing tooltips, additional details, or any other content that should be revealed on hover.

> Built on the headless `dioxus_primitives::HoverCard` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add hover_card`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::hover_card::{HoverCard, HoverCardTrigger, HoverCardContent};
```

## Component Structure

```rust
// The HoverCard component wraps the trigger element and the content that will be displayed on hover.
HoverCard {
    HoverCardTrigger {
        // Anything inside the trigger (icon, text, rich markup) acts as the hover target.
        {children}
    }
    HoverCardContent {
        side: ContentSide::Bottom,
        align: ContentAlign::Start,
        {children}
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `HoverCard` | `HoverCard::RootProps` | `HoverCard` sub-component. |
| `HoverCardTrigger` | `HoverCard::TriggerProps` | `HoverCardTrigger` sub-component. |
| `HoverCardContent` | `HoverCard::PopupProps` | `HoverCardContent` sub-component. |

## Props & API Reference

### `HoverCard`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `open` | `ReadSignal<Option<bool>>` | `None` | Whether the hover card is open |
| `default_open` | `bool` | `default` | Default open state |
| `on_open_change` | `Callback<bool>` | `default` | Callback when open state changes |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the hover card is disabled |

### `HoverCardTrigger`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `default` | Optional ID for the trigger element |

### `HoverCardContent`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `default` | Optional ID for the hover card content |
| `side` | `ContentSide` | `ContentSide::Top` | Side of the trigger to place the hover card |
| `align` | `ContentAlign` | `ContentAlign::Center` | Alignment of the hover card relative to the trigger |
| `force_mount` | `bool` | `true` | Whether to force the hover card to stay open when hovered |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-align` | Resolved alignment relative to the anchor (`start`, `center`, `end`). |
| `data-disabled` | Present when the control or item is disabled. |
| `data-side` | Resolved popover/tooltip placement side (`top`, `right`, `bottom`, `left`). |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="button"`, `role="tooltip"`
- **ARIA Attributes:** `aria-describedby`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::HoverCard`.
