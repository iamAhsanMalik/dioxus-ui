The context menu component can be used to define a context menu that is displayed when the user right-clicks on an element. It can contain various menu items that the user can interact with.

> Built on the headless `dioxus_primitives::ContextMenu` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add context_menu`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::context_menu::{ContextMenu, ContextMenuTrigger, ContextMenuContent, ContextMenuItem};
```

## Component Structure

```rust
// The context menu component must wrap all context menu items.
ContextMenu {
    // The context menu trigger is the element that will display the context menu when right-clicked.
    ContextMenuTrigger {
        // The content of the trigger
        {children}
    }
    // The context menu content contains all the items that will be displayed in the context menu.
    ContextMenuContent {
        // Each context menu item represents an individual action in the context menu. Items are displayed in order based on the order of the index property.
        ContextMenuItem {
            // The index of the item, used to determine the order in which items are displayed.
            index: 0,
            // The value of the item which will be passed to the on_select callback when the item is selected.
            value: "",
            on_select: |value: String| {
                // This callback is triggered when the item is selected.
                // The value parameter contains the value of the selected item.
            },
        }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `ContextMenu` | `ContextMenu::RootProps` | `ContextMenu` sub-component. |
| `ContextMenuTrigger` | `ContextMenu::TriggerProps` | `ContextMenuTrigger` sub-component. |
| `ContextMenuContent` | `ContextMenu::PopupProps` | `ContextMenuContent` sub-component. |
| `ContextMenuItem` | `ContextMenu::ItemProps` | `ContextMenuItem` sub-component. |

## Props & API Reference

### `ContextMenu`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `disabled` | `ReadSignal<bool>` | `false` | Whether the context menu is disabled |
| `open` | `ReadSignal<Option<bool>>` | `None` | Whether the context menu is open |
| `default_open` | `bool` | `default` | Default open state |
| `on_open_change` | `Callback<bool>` | `default` | Callback when open state changes |
| `roving_loop` | `ReadSignal<bool>` | `true` | Whether focus should loop around when reaching the end. |

### `ContextMenuContent`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `None` | The ID of the context menu content element. |

### `ContextMenuItem`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `disabled` | `ReadSignal<bool>` | `false` | Whether the item is disabled |
| `value` | `ReadSignal<String>` | `required` | The value of the menu item |
| `index` | `ReadSignal<usize>` | `required` | The index of the item in the menu |
| `on_select` | `Callback<String>` | `default` | Callback when the item is selected |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-closed` | Present while the overlay or popup is closed or exiting. |
| `data-disabled` | Present when the control or item is disabled. |
| `data-open` | Present when the disclosure, overlay, or popup is open. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="button"`, `role="menu"`, `role="menuitem"`
- **ARIA Attributes:** `aria-disabled`, `aria-expanded`, `aria-haspopup`, `aria-orientation`

| Key | Action |
| :--- | :--- |
| `Enter` | Activates the focused control, selects the highlighted item, or commits inline edits. |
| `Space` | Toggles checkboxes/switches, activates buttons, or opens triggers. |
| `Escape` | Closes open popups/dialogs, cancels active edits, and restores trigger focus. |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `Home` | Jumps focus to the first item or minimum bound. |
| `End` | Jumps focus to the last item or maximum bound. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::ContextMenu`.
