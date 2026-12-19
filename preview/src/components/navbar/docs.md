The Navbar component can be used to display a navigation bar with collapsible sections.

> Built on the headless `dioxus_primitives::Navbar` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add navbar`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::navbar::{Navbar, NavbarNav, NavbarTrigger, NavbarContent, NavbarItem};
```

## Component Structure

```rust
// The Navbar component wraps the entire menu bar and contains the individual menus in the order of their index.
Navbar {
    // The NavbarNav contains the individual menus that can be opened.
    NavbarNav {
        // The index of the menu, used to determine the order in which menus are displayed.
        index: 0,
        // The menubar trigger is the element that will display the menu when activated.
        NavbarTrigger {
            // The content of the trigger button
            {children}
        }
        // The menubar content contains all the items that will be displayed in the menu when it is opened.
        NavbarContent {
            // Each menubar item represents an individual items in the menu.
            NavbarItem {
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
| `Navbar` | `Navbar::RootProps` | `Navbar` sub-component. |
| `NavbarNav` | `Navbar::NavProps` | `NavbarNav` sub-component. |
| `NavbarTrigger` | `Navbar::TriggerProps` | `NavbarTrigger` sub-component. |
| `NavbarContent` | `Navbar::PopupProps` | `NavbarContent` sub-component. |
| `NavbarItem` | `Navbar::ItemProps` | `NavbarItem` sub-component. |

## Props & API Reference

### `Navbar`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the navbar is disabled. |
| `roving_loop` | `ReadSignal<bool>` | `true` | Whether focus should loop around when reaching the end. |

### `NavbarNav`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `ReadSignal<usize>` | `required` | The index of this nav item in the navbar. This is used to define the focus order for keyboard navigation. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether this nav item is disabled. |

### `NavbarContent`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `None` | The id of the content element. |

### `NavbarItem`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `ReadSignal<usize>` | `required` | The index of this item within the nav. This is used to define the focus order for keyboard navigation. |
| `value` | `String` | `required` | The value associated with this nav item. This will be passed to the `Self::on_select` callback when the item is selected. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether this nav item is disabled. |
| `on_select` | `Callback<String>` | `default` | Callback fired when the item is selected. The `Self::value` will be passed to this callback when the item is selected. |
| `class` | `Option<String>` | `None` | The class attribute for the `a` tag. |
| `active_class` | `Option<String>` | `None` | A class to apply to the generate HTML anchor tag if the `target` route is active. |
| `new_tab` | `bool` | `default` | When `true`, the `target` route will be opened in a new tab. This does not change whether the `Link` is active or not. |
| `onclick` | `Option<EventHandler<MouseEvent>>` | `None` | The onclick event handler. |
| `onmounted` | `Option<EventHandler<MountedEvent>>` | `None` | The onmounted event handler. Fired when the `<a>` element is mounted. |
| `onclick_only` | `bool` | `default` | Whether the default behavior should be executed if an `onclick` handler is provided. 1. When `onclick` is `None` (default if not specified), `onclick_only` has no effect. 2. If `onclick_only` is `false` (default if not specified), the provided `onclick` handler will be executed after the links regular functionality. 3. If `onclick_only` is `true`, only the provided `onclick` handler will be executed. |
| `rel` | `Option<String>` | `None` | The rel attribute for the generated HTML anchor tag. For external `a`s, this defaults to `noopener noreferrer`. |
| `to` | `NavigationTarget` | `required` | The navigation target. Roughly equivalent to the href attribute of an HTML anchor tag. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-open-menu-direction` | State or structural hook `data-open-menu-direction` applied by the primitive. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="menu"`, `role="menubar"`, `role="menuitem"`, `role="navigation"`
- **ARIA Attributes:** `aria-expanded`, `aria-haspopup`, `aria-label`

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
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Navbar`.
