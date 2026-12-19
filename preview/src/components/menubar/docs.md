The Menubar component can be used to display a menu bar with collapsible menus.

> Built on the headless `dioxus_primitives::Menubar` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add menubar`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::menubar::{Menubar, MenubarMenu, MenubarTrigger, MenubarContent, MenubarItem};
```

## Component Structure

```rust
// The Menubar component wraps the entire menu bar and contains the individual menus in the order of their index.
Menubar {
    // The MenubarMenu contains the individual menus that can be opened.
    MenubarMenu {
        // The index of the menu, used to determine the order in which menus are displayed.
        index: 0,
        // The menubar trigger is the element that will display the menu when activated.
        MenubarTrigger {
            // The content of the trigger button
            {children}
        }
        // The menubar content contains all the items that will be displayed in the menu when it is opened.
        MenubarContent {
            // Each menubar item represents an individual items in the menu.
            MenubarItem {
                // The value of the item which will be passed to the on_select callback when the item is selected.
                value: "",
                on_select: |value: String| {
                    // This callback is triggered when the item is selected.
                    // The value parameter contains the value of the selected item.
                },
            }
        }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Menubar` | `Menubar::RootProps` | `Menubar` sub-component. |
| `MenubarMenu` | `Menubar::MenuProps` | `MenubarMenu` sub-component. |
| `MenubarTrigger` | `Menubar::TriggerProps` | `MenubarTrigger` sub-component. |
| `MenubarContent` | `Menubar::PopupProps` | `MenubarContent` sub-component. |
| `MenubarItem` | `Menubar::ItemProps` | `MenubarItem` sub-component. |

## Props & API Reference

### `Menubar`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the menubar is disabled. |
| `roving_loop` | `ReadSignal<bool>` | `true` | Whether focus should loop around when reaching the end. |

### `MenubarMenu`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `ReadSignal<usize>` | `required` | The index of this menu in the menubar. This is used to define the focus order for keyboard navigation. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether this menu is disabled. |

### `MenubarContent`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `None` | The id of the content element. |

### `MenubarItem`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `ReadSignal<usize>` | `required` | The index of this item within the `Popup`. This is used to define the focus order for keyboard navigation. |
| `value` | `String` | `required` | The value associated with this menu item. This value will be passed to the `Self::on_select` callback when the item is selected. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether this menu item is disabled. |
| `on_select` | `Callback<String>` | `default` | Callback fired when the item is selected. The `Self::value` will be passed as an argument. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="menu"`, `role="menubar"`, `role="menuitem"`
- **ARIA Attributes:** `aria-expanded`, `aria-haspopup`

| Key | Action |
| :--- | :--- |
| `Enter` | Activates the focused control, selects the highlighted item, or commits inline edits. |
| `Space` | Toggles checkboxes/switches, activates buttons, or opens triggers. |
| `Escape` | Closes open popups/dialogs, cancels active edits, and restores trigger focus. |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `ArrowRight` | Moves focus right, expands branches, or increments numeric controls. |
| `ArrowLeft` | Moves focus left, collapses branches, or decrements numeric controls. |
| `Home` | Jumps focus to the first item or minimum bound. |
| `End` | Jumps focus to the last item or maximum bound. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Menubar`.
