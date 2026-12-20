The Toggle Group component is used to create a group of toggle buttons that allows the user to select one or more options from a set. It is useful for creating a set of options.

> Built on the headless `dioxus_primitives::ToggleGroup` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add toggle_group`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::ToggleGroup;
```

## Component Structure

```rust
// The ToggleGroup component wraps all toggle items in the group.
ToggleGroup::Root {
    // The orientation of the toggle group, true for horizontal and false for vertical.
    horizontal: true,
    // The toggle item represents each individual toggle button in the group.
    ToggleGroup::Item {
        // The index of the toggle item, used to determine the order in which items are focused.
        index: 0,
        // The contents of the toggle item button
        {children}
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `ToggleGroup::Root` | `ToggleGroup::RootProps` | `ToggleGroup::Root` sub-component. |
| `ToggleGroup::Item` | `ToggleGroup::ItemProps` | `ToggleGroup::Item` sub-component. |

## Props & API Reference

### `ToggleGroup::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `default_pressed` | `HashSet<usize>` | `default` | The default pressed items if the component is not controlled. |
| `pressed` | `ReadSignal<Option<HashSet<usize>>>` | `None` | The currently pressed items. This can be used to drive the component when controlled. |
| `on_pressed_change` | `Callback<HashSet<usize>>` | `default` | Callback to handle changes in pressed state |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the toggle group is disabled |
| `allow_multiple_pressed` | `ReadSignal<bool>` | `default` | If multiple items can be pressed at the same time. If this is false, only one item can be pressed at a time (radio-style). |
| `horizontal` | `ReadSignal<bool>` | `default` | Whether the toggle group is horizontal or vertical. |
| `roving_loop` | `ReadSignal<bool>` | `true` | Whether focus should loop around when reaching the end. |

### `ToggleGroup::Item`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `ReadSignal<usize>` | `required` | The index of the item within the `Root`. This is used to order the items for keyboard navigation. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the toggle item is disabled. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-allow-multiple-pressed` | State or structural hook `data-allow-multiple-pressed` applied by the primitive. |
| `data-orientation` | Layout orientation (`horizontal` or `vertical`). |

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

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
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::ToggleGroup`.
