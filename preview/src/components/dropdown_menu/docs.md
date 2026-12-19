The DropdownMenu component is used to create a dropdown menu that can be triggered by a button click. It allows users to select an option from a list of items.

> Built on the headless `dioxus_primitives::DropdownMenu` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add dropdown_menu`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::dropdown_menu::{DropdownMenu, DropdownMenuTrigger, DropdownMenuContent, DropdownMenuItem};
```

## Component Structure

```rust
// The dropdown menu component must wrap all dropdown items.
DropdownMenu {
    // The dropdown menu trigger is the button that will display the dropdown menu when clicked.
    DropdownMenuTrigger {
        // The content of the trigger to display inside the button.
        {children}
    }
    // The dropdown menu content contains all the items that will be displayed in the dropdown menu.
    DropdownMenuContent {
        // Each dropdown menu item represents an individual option in the dropdown menu. Items are displayed in order based on the order of the index property.
        DropdownMenuItem {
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
| `DropdownMenu` | `Menu::RootProps` | `DropdownMenu` sub-component. |
| `DropdownMenuTrigger` | `Menu::TriggerProps` | `DropdownMenuTrigger` sub-component. |
| `DropdownMenuContent` | `Menu::PopupProps` | `DropdownMenuContent` sub-component. |
| `DropdownMenuItem` | `Menu::ItemProps` | `DropdownMenuItem` sub-component. |

## Props & API Reference

### `DropdownMenu`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `open` | `ReadSignal<Option<bool>>` | `None` | Whether the dropdown menu is open. If not provided, the component will be uncontrolled and use `default_open`. |
| `default_open` | `bool` | `default` | Default open state if the component is not controlled. |
| `on_open_change` | `Callback<bool>` | `default` | Callback when the open state changes. This is called when the dropdown menu is opened or closed. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the dropdown menu is disabled. If true, the menu will not open and items will not be selectable. |
| `roving_loop` | `ReadSignal<bool>` | `true` | Whether focus should loop around when reaching the end. |

### `DropdownMenuTrigger`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `r#as` | `Option<Callback<Vec<Attribute>, Element>>` | `default` | Render the trigger element as a custom component/element. |

### `DropdownMenuContent`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `None` | The ID of the dropdown menu content element. If not provided, a unique ID will be generated. |

### `DropdownMenuItem`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<T>` | `required` | The value of the item, which will be passed to the `on_select` callback when clicked. |
| `index` | `ReadSignal<usize>` | `required` | The index of the item within the `Popup`. This is used to order the items for keyboard navigation. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the item is disabled. If true, the item will not be clickable and will not respond to keyboard events. Defaults to false. |
| `on_select` | `Callback<T>` | `default` | The callback function that will be called when the item is selected. The value of the item will be passed as an argument. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="listbox"`, `role="option"`
- **ARIA Attributes:** `aria-expanded`, `aria-haspopup`, `aria-labelledby`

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
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::DropdownMenu`.
