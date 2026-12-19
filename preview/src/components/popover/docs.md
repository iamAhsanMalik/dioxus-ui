The Popover primitive provides an interactive modal that is positioned relative to the target element. It can be used to display additional options, or actions related to the trigger.

> Built on the headless `dioxus_primitives::Popover` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add popover`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::popover::{PopoverRoot, PopoverTrigger, PopoverContent};
```

## Component Structure

```rust
// The PopoverRoot is the root component that contains the trigger and content.
PopoverRoot {
    // The PopoverTrigger contains the elements that will trigger the popover to display when clicked.
    PopoverTrigger {
        "Show Popover"
    }
    // The PopoverContent contains the content that will be displayed when the user clicks on the trigger.
    PopoverContent {
        side: ContentSide::Top,
        align: ContentAlign::Center,
        {children}
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `PopoverRoot` | `Popover::RootProps` | `PopoverRoot` sub-component. |
| `PopoverTrigger` | `Popover::TriggerProps` | `PopoverTrigger` sub-component. |
| `PopoverContent` | `Popover::PopupProps` | `PopoverContent` sub-component. |

## Props & API Reference

### `PopoverRoot`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `is_modal` | `ReadSignal<bool>` | `true` | Whether the popover is a modal and should capture focus. |
| `open` | `ReadSignal<Option<bool>>` | `None` | The controlled open state of the popover. |
| `default_open` | `bool` | `default` | The default open state when uncontrolled. |
| `on_open_change` | `Callback<bool>` | `default` | Callback fired when the open state changes. |
| `id` | `ReadSignal<Option<String>>` | `None` | The id of the popover root element. |

### `PopoverContent`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `None` | The id of the popover content element. |
| `class` | `Option<String>` | `default` | CSS class for the popover content. |
| `side` | `ContentSide` | `ContentSide::Bottom` | Side of the trigger to place the popover. |
| `align` | `ContentAlign` | `ContentAlign::Center` | Alignment of the popover relative to the trigger. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-align` | Resolved alignment relative to the anchor (`start`, `center`, `end`). |
| `data-closed` | Present while the overlay or popup is closed or exiting. |
| `data-disabled` | Present when the control or item is disabled. |
| `data-open` | Present when the disclosure, overlay, or popup is open. |
| `data-popup-open` | Present on a trigger while its associated popup is open. |
| `data-side` | Resolved popover/tooltip placement side (`top`, `right`, `bottom`, `left`). |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="dialog"`
- **ARIA Attributes:** `aria-describedby`, `aria-expanded`, `aria-haspopup`, `aria-hidden`, `aria-labelledby`, `aria-modal`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Popover`.
