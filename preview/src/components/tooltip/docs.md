The Tooltip component is used to display additional information when a user hovers over an element.

> Built on the headless `dioxus_primitives::Tooltip` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add tooltip`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::tooltip::{Tooltip, TooltipTrigger, TooltipContent};
```

## Component Structure

```rust
// The Tooltip component wraps the trigger element and the content that will be displayed on hover.
Tooltip {
    // The TooltipTrigger contains the elements that will trigger the tooltip to display when hovered over.
    TooltipTrigger {
        // The elements that will trigger the tooltip when hovered over.
        {children}
    }
    // The TooltipContent contains the content that will be displayed when the user hovers over the trigger.
    TooltipContent {
        // The side of the TooltipTrigger where the content will be displayed. Can be one of Top, Right, Bottom, or Left.
        side: ContentSide::Top,
        // The alignment of the TooltipContent relative to the TooltipTrigger. Can be one of Start, Center, or End.
        align: ContentAlign::Center,
        // The content of the tooltip, which can include text, images, or any other elements.
        {children}
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Tooltip` | `Tooltip::RootProps` | `Tooltip` sub-component. |
| `TooltipTrigger` | `Tooltip::TriggerProps` | `TooltipTrigger` sub-component. |
| `TooltipContent` | `Tooltip::PopupProps` | `TooltipContent` sub-component. |

## Props & API Reference

### `Tooltip`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `open` | `ReadSignal<Option<bool>>` | `None` | Whether the tooltip is open |
| `default_open` | `bool` | `default` | Default open state when uncontrolled |
| `on_open_change` | `Callback<bool>` | `default` | Callback when open state changes |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the tooltip is disabled |

### `TooltipTrigger`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `Option<String>` | `default` | Optional ID for the trigger element |
| `r#as` | `Option<Callback<Vec<Attribute>, Element>>` | `default` | Render the trigger element as a custom component/element. |

### `TooltipContent`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `default` | Optional ID for the tooltip content |
| `side` | `ContentSide` | `ContentSide::Top` | Side of the trigger to place the tooltip |
| `align` | `ContentAlign` | `ContentAlign::Center` | Alignment of the tooltip relative to the trigger |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-align` | Resolved alignment relative to the anchor (`start`, `center`, `end`). |
| `data-disabled` | Present when the control or item is disabled. |
| `data-side` | Resolved popover/tooltip placement side (`top`, `right`, `bottom`, `left`). |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="tooltip"`
- **ARIA Attributes:** Standard accessible naming and focus attributes

| Key | Action |
| :--- | :--- |
| `Escape` | Closes open popups/dialogs, cancels active edits, and restores trigger focus. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Tooltip`.
