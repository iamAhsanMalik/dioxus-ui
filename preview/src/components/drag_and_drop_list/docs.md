Allows users to create vertically sortable lists supporting drag and drop, touch or keyboard input.

> Built on the headless `dioxus_primitives::DragAndDropList` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add drag_and_drop_list`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::DragAndDropList;
use dioxus_components::drag_and_drop_list::RemoveButton;
```

## Component Structure

```rust
DragAndDropList::Root {
    // Items to be rendered
    items
    // Whether the list items should be removable
    is_removable
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `DragAndDropList::Root` | `DragAndDropListProps` | `DragAndDropList::Root` sub-component. |
| `DragAndDropList::Item` | `DragAndDropList::ItemProps` | `DragAndDropList::Item` sub-component. |
| `DragAndDropList::Items` | `DragAndDropList::ItemsProps` | `DragAndDropList::Items` sub-component. |
| `DragAndDropList::DropIndicator` | `DragAndDropList::DropIndicatorProps` | `DragAndDropList::DropIndicator` sub-component. |
| `RemoveButton` | `Inline props` | `RemoveButton` sub-component. |

## Props & API Reference

### `DragAndDropList::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `items` | `Vec<Element>` | `required` | Items (labels) to be rendered. |
| `is_removable` | `bool` | `default` | Set if the list items should be removable |
| `aria_label` | `Option<String>` | `default` | Accessible label for the list |

### `DragAndDropList::Item`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `usize` | `required` | The index of the item in the list |
| `item_key` | `Option<String>` | `default` | Stable identity for this item. Pass the same value as the item's `key:` when manually rendering sortable items. |

### `DragAndDropList::Items`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `required` | Accessible label for the list. |

### `DragAndDropList::DropIndicator`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `usize` | `required` | The index of the item this indicator is adjacent to. |
| `position` | `&'static str` | `required` | The indicator position relative to the item. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-drop-at-origin` | State or structural hook `data-drop-at-origin` applied by the primitive. |
| `data-focus-visible` | State or structural hook `data-focus-visible` applied by the primitive. |
| `data-is-grabbing` | State or structural hook `data-is-grabbing` applied by the primitive. |
| `data-position` | Drop target insertion indicator (`before` or `after`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="status"`
- **ARIA Attributes:** `aria-atomic`, `aria-describedby`, `aria-grabbed`, `aria-label`, `aria-live`, `aria-roledescription`

| Key | Action |
| :--- | :--- |
| `Enter` | Activates the focused control, selects the highlighted item, or commits inline edits. |
| `Space` | Toggles checkboxes/switches, activates buttons, or opens triggers. |
| `Escape` | Closes open popups/dialogs, cancels active edits, and restores trigger focus. |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `Home` | Jumps focus to the first item or minimum bound. |
| `End` | Jumps focus to the last item or maximum bound. |
| `Delete / Backspace` | Removes the active tag/item or clears the current slot. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::DragAndDropList`.
