Command palettes provide instant keyboard-first search and action selection (`combobox` + `listbox`).

> Built on the headless `dioxus_primitives::Command` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add command`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Command;
```

## Component Structure

```rust
Command::Root {
    Command::Input { placeholder: "Type a command..." }
    Command::List {
        Command::Empty { "No results found." }
        Command::Group {
            Command::Item { value: "calendar".to_string(), "Calendar" }
        }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Command::Root` | `dioxus_primitives::Command::RootProps` | `Command::Root` sub-component. |
| `Command::Input` | `dioxus_primitives::Command::InputProps` | `Command::Input` sub-component. |
| `Command::List` | `dioxus_primitives::Command::ListProps` | `Command::List` sub-component. |
| `Command::Empty` | `dioxus_primitives::Command::EmptyProps` | `Command::Empty` sub-component. |
| `Command::Group` | `dioxus_primitives::Command::GroupProps` | `Command::Group` sub-component. |
| `Command::GroupLabel` | `dioxus_primitives::Command::GroupLabelProps` | `Command::GroupLabel` sub-component. |
| `Command::Item` | `dioxus_primitives::Command::ItemProps` | `Command::Item` sub-component. |
| `Command::Separator` | `dioxus_primitives::Command::SeparatorProps` | `Command::Separator` sub-component. |

## Props & API Reference

### `Command::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `list_id` | `ReadSignal<Option<String>>` | `default` | Optional ID for the command listbox. |
| `default_query` | `String` | `default` | Initial search query. |
| `loop_navigation` | `ReadSignal<bool>` | `true` | Whether arrow navigation wraps from end to start (defaults to `true`). |
| `on_select` | `Callback<String>` | `default` | Called when an item is selected via click or Enter. |
| `on_query_change` | `Callback<String>` | `default` | Called when the search query changes. |

### `Command::Input`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `placeholder` | `Option<String>` | `default` | Optional placeholder text. |
| `on_value_change` | `Callback<String>` | `default` | Called when the search input value changes. |

### `Command::List`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Suggestions"` | Accessible label for the command listbox. |

### `Command::Item`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `String` | `required` | Unique value identifying this command item. |
| `keywords` | `Option<String>` | `default` | Optional extra keywords used for filtering alongside `value`. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether this item is disabled. |
| `on_select` | `Callback<String>` | `default` | Optional per-item selection callback. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-command` | State or structural hook `data-command` applied by the primitive. |
| `data-command-empty` | State or structural hook `data-command-empty` applied by the primitive. |
| `data-command-group` | State or structural hook `data-command-group` applied by the primitive. |
| `data-command-group-label` | State or structural hook `data-command-group-label` applied by the primitive. |
| `data-command-input` | State or structural hook `data-command-input` applied by the primitive. |
| `data-command-item` | State or structural hook `data-command-item` applied by the primitive. |
| `data-command-list` | State or structural hook `data-command-list` applied by the primitive. |
| `data-command-separator` | State or structural hook `data-command-separator` applied by the primitive. |
| `data-disabled` | Present when the control or item is disabled. |
| `data-selected` | Present when the item, tab, option, or row is selected. |
| `data-value` | State or structural hook `data-value` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="combobox"`, `role="group"`, `role="listbox"`, `role="option"`, `role="presentation"`
- **ARIA Attributes:** `aria-activedescendant`, `aria-autocomplete`, `aria-controls`, `aria-disabled`, `aria-expanded`, `aria-hidden`, `aria-label`, `aria-selected`

| Key | Action |
| :--- | :--- |
| `Enter` | Activates the focused control, selects the highlighted item, or commits inline edits. |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `Home` | Jumps focus to the first item or minimum bound. |
| `End` | Jumps focus to the last item or maximum bound. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Command`.
