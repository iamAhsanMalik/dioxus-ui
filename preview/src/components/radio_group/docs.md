The RadioGroup component is used to create a group of radio buttons that allows the user to select one option from a set.

> Built on the headless `dioxus_primitives::RadioGroup` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add radio_group`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::RadioGroup;
```

## Component Structure

```rust
// The RadioGroup component wraps all radio items in the group.
RadioGroup::Root {
    // The value property represents the currently selected radio button in the group.
    value: "option1",
    on_value_change: |value: String| {
        // This callback is triggered when the selected radio button changes.
        // The value parameter contains the value of the newly selected radio button.
    },
    // The RadioItem component represents each individual radio button in the group.
    RadioGroup::Item {
        // The index of the radio item, used to determine the order in which items are displayed.
        index: 0,
        // The value of the radio button, which is used to identify the selected option and will be passed to the on_value_change callback when selected.
        value: "option1",
        // The contents of the radio item button
        {children}
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `RadioGroup::Root` | `RadioGroup::RootProps` | `RadioGroup::Root` sub-component. |
| `RadioGroup::Item` | `RadioGroup::ItemProps` | `RadioGroup::Item` sub-component. |

## Props & API Reference

### `RadioGroup::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<Option<String>>` | `None` | The controlled value of the selected radio item. |
| `default_value` | `String` | `default` | The default selected value when uncontrolled. |
| `on_value_change` | `Callback<String>` | `default` | Callback fired when the selected value changes. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the radio group is disabled. |
| `required` | `ReadSignal<bool>` | `default` | Whether the radio group is required in a form. |
| `name` | `ReadSignal<String>` | `default` | The name attribute for form submission. |
| `horizontal` | `ReadSignal<bool>` | `default` | Whether the radio group is horizontal. |
| `roving_loop` | `ReadSignal<bool>` | `true` | Whether focus should loop around when reaching the end. |

### `RadioGroup::Item`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `ReadSignal<String>` | `required` | The value of the radio item. This will be passed to `RootProps::on_value_change` when selected. |
| `index` | `ReadSignal<usize>` | `required` | The index of the radio item within the `Root`. This is used to order the items for keyboard navigation. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the radio item is disabled. |
| `id` | `Option<String>` | `None` | Optional ID for the radio item element. |
| `class` | `Option<String>` | `None` | Optional class for the radio item element. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-orientation` | Layout orientation (`horizontal` or `vertical`). |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="radio"`, `role="radiogroup"`
- **ARIA Attributes:** `aria-checked`, `aria-required`

| Key | Action |
| :--- | :--- |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `ArrowRight` | Moves focus right, expands branches, or increments numeric controls. |
| `ArrowLeft` | Moves focus left, collapses branches, or decrements numeric controls. |
| `Home` | Jumps focus to the first item or minimum bound. |
| `End` | Jumps focus to the last item or maximum bound. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::RadioGroup`.
