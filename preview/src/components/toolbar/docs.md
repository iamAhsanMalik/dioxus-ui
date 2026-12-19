The toolbar component is a flexible and customizable component that can be used to create a variety of toolbars. It can be used to create a simple toolbar with a title, or a more complex toolbar with multiple buttons and actions.

> Built on the headless `dioxus_primitives::Toolbar` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add toolbar`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::toolbar::{Toolbar, ToolbarButton, ToolbarSeparator, ToolbarGroup};
```

## Component Structure

```rust
// The Toolbar component wraps all toolbar items.
Toolbar {
    // The aria_label of the toolbar, used for accessibility purposes.
    aria_label: "Toolbar Title",
    // The ToolbarButton component represents each individual button in the toolbar.
    ToolbarButton {
        // The index of the toolbar button, used to determine the order in which buttons are focused.
        index: 0,
        on_click: |_: ()| {
            // This callback is triggered when the button is clicked.
        },
        // The contents of the toolbar button
        {children}
    }
    // The ToolbarSeparator component represents a separator line in the toolbar.
    ToolbarSeparator {
        // The orientation of the separator, true for horizontal and false for vertical.
        horizontal: true,
        // The decorative property controls if the separator is decorative and should not be visible to screen readers.
        decorative: false,
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Toolbar` | `Toolbar::RootProps` | `Toolbar` sub-component. |
| `ToolbarButton` | `Toolbar::ButtonProps` | `ToolbarButton` sub-component. |
| `ToolbarSeparator` | `Toolbar::SeparatorProps` | `ToolbarSeparator` sub-component. |
| `ToolbarGroup` | `Inline props` | `ToolbarGroup` sub-component. |

## Props & API Reference

### `Toolbar`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the toolbar is disabled |
| `horizontal` | `ReadSignal<bool>` | `true` | Whether the toolbar is horizontal (true) or vertical (false) |
| `aria_label` | `Option<String>` | `default` | ARIA label for the toolbar |

### `ToolbarButton`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `ReadSignal<usize>` | `required` | Index of the button in the toolbar. This is used to define the focus order for keyboard navigation. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the button is disabled |
| `on_click` | `Callback<()>` | `default` | Callback when the button is clicked |

### `ToolbarSeparator`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `horizontal` | `Option<bool>` | `default` | Whether the separator is horizontal (true) or vertical (false) |
| `decorative` | `bool` | `false` | If the separator is decorative and should not be classified as a separator to the ARIA standard. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-orientation` | Layout orientation (`horizontal` or `vertical`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="toolbar"`
- **ARIA Attributes:** `aria-label`, `aria-orientation`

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
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Toolbar`.
