A Tag Group is a focusable group of tags (labels, categories, filters and similar items) with keyboard navigation, optional selection and removal.

> Built on the headless `dioxus_primitives::TagGroup` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add tag_group`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::TagGroup;
use dioxus_components::tag_group::RemoveButton;
```

## Component Structure

```rust
TagGroup::Root {
    value: Some(value.into()),
    on_value_change: move |value| { /* ... */ },
    TagGroup::Label { "Labels" }
    TagGroup::List {
        TagGroup::Empty { "No tags" }
        TagGroup::Item { index: 0usize, value: "bug", "bug" RemoveButton {} }
        TagGroup::Item { index: 1usize, value: "feature", disabled: true, "feature" }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `TagGroup::Root` | `TagGroup::RootProps` | `TagGroup::Root` sub-component. |
| `TagGroup::Multi` | `TagGroup::MultiProps` | `TagGroup::Multi` sub-component. |
| `TagGroup::Label` | `TagGroup::LabelProps` | `TagGroup::Label` sub-component. |
| `TagGroup::Empty` | `TagGroup::EmptyProps` | `TagGroup::Empty` sub-component. |
| `TagGroup::List` | `TagGroup::ListProps` | `TagGroup::List` sub-component. |
| `TagGroup::Item` | `TagProps` | `TagGroup::Item` sub-component. |
| `RemoveButton` | `Inline props` | `RemoveButton` sub-component. |

## Props & API Reference

### `TagGroup::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `Option<ReadSignal<Option<T>>>` | `default` | Controlled selected value. `None` in the signal means no tag is selected. |
| `default_value` | `Option<T>` | `default` | Initial value when uncontrolled. |
| `on_value_change` | `Callback<Option<T>>` | `default` | Called when the selected value changes. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the entire tag group is disabled. |
| `selectable` | `ReadSignal<bool>` | `true` | Whether tags can be selected. When `false`, tags remain focusable but not selectable. |
| `allow_empty_selection` | `ReadSignal<bool>` | `true` | Whether clicking or pressing Space/Enter on the selected tag clears the selection. |
| `escape_clears_selection` | `ReadSignal<bool>` | `true` | Whether pressing Escape clears the current selection. |
| `roving_loop` | `ReadSignal<bool>` | `true` | Whether keyboard focus loops from the last tag to the first and vice versa. |

### `TagGroup::Multi`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `values` | `ReadSignal<Option<Vec<T>>>` | `default` | Controlled selected values. |
| `default_values` | `Vec<T>` | `default` | Initial values when uncontrolled. |
| `on_values_change` | `Callback<Vec<T>>` | `default` | Called when the selected values change. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the entire tag group is disabled. |
| `selectable` | `ReadSignal<bool>` | `true` | Whether tags can be selected. When `false`, tags remain focusable but not selectable. |
| `allow_empty_selection` | `ReadSignal<bool>` | `true` | Whether clicking or pressing Space/Enter on a selected tag deselects it. When `false`, the last remaining selected tag cannot be deselected. |
| `escape_clears_selection` | `ReadSignal<bool>` | `true` | Whether pressing Escape clears the current selection. |
| `roving_loop` | `ReadSignal<bool>` | `true` | Whether keyboard focus loops from the last tag to the first and vice versa. |

### `TagGroup::Label`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `default` | Optional ID for the label element. |

### `TagGroup::Item`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<String>` | `required` | — |
| `text_value` | `ReadSignal<Option<String>>` | `default` | — |
| `index` | `ReadSignal<usize>` | `required` | — |
| `id` | `ReadSignal<Option<String>>` | `default` | — |
| `disabled` | `ReadSignal<bool>` | `default` | — |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-selected` | Present when the item, tab, option, or row is selected. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="grid"`, `role="gridcell"`, `role="row"`
- **ARIA Attributes:** `aria-colcount`, `aria-colindex`, `aria-disabled`, `aria-label`, `aria-labelledby`, `aria-multiselectable`, `aria-rowindex`, `aria-selected`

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
| `Delete / Backspace` | Removes the active tag/item or clears the current slot. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::TagGroup`.
