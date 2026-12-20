The Tabs component is used to create a tabbed interface, allowing users to switch between different views or sections of content.

> Built on the headless `dioxus_primitives::Tabs` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add tabs`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Tabs;
use dioxus_components::tabs::TabsVariant;
```

## Component Structure

```rust
// The Tabs component wraps all tab triggers and contents and orders them based on their index.
Tabs::Root {
    // The TabList component contains all the tab triggers
    Tabs::List {
        // The TabTrigger component is used to create a clickable tab button that switches the active tab.
        Tabs::Trigger {
            // The index of the tab trigger, used to determine the focus order of the tabs.
            index: 0,
            // The value of the tab trigger, which must be unique and is used to identify the active tab.
            value: "tab1",
            // The contents of the tab trigger button
            {children}
        }
    }
    // The TabContent component contains the content that is displayed when the corresponding tab is active.
    Tabs::Content {
        // The index of the tab content, used to determine the focus order of the tabs.
        index: 0,
        // The value of the tab content, which must match the value of the corresponding TabTrigger to be displayed.
        value: "tab1",
        // The content of the tab, which is displayed when the tab is active.
        {children}
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Tabs::Root` | `TabsProps` | `Tabs::Root` sub-component. |
| `Tabs::List` | `Tabs::ListProps` | `Tabs::List` sub-component. |
| `Tabs::Trigger` | `Tabs::TabProps` | `Tabs::Trigger` sub-component. |
| `Tabs::Content` | `Tabs::PanelProps` | `Tabs::Content` sub-component. |

## Props & API Reference

### `Tabs::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `class` | `String` | `default` | The class of the tabs component. |
| `value` | `ReadSignal<Option<String>>` | `None` | The controlled value of the active tab. |
| `default_value` | `String` | `default` | The default active tab value when uncontrolled. |
| `on_value_change` | `Callback<String>` | `default` | Callback fired when the active tab changes. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the tabs are disabled. |
| `horizontal` | `ReadSignal<bool>` | `default` | Whether the tabs are horizontal. |
| `roving_loop` | `ReadSignal<bool>` | `true` | Whether focus should loop around when reaching the end. |
| `variant` | `TabsVariant` | `default` | The variant of the tabs component. |

### `Tabs::Trigger`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `String` | `required` | The value of the tab trigger, which is used to identify the corresponding tab content. This must match the `value` prop of the corresponding `Panel`. |
| `index` | `ReadSignal<usize>` | `required` | The index of the tab trigger. This is used to define the focus order for keyboard navigation. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the tab trigger is disabled. |
| `id` | `Option<String>` | `None` | The ID of the tab trigger element. |
| `class` | `Option<String>` | `None` | The class of the tab trigger element. |

### `Tabs::Content`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `String` | `required` | The value of the tab content, which must match the `value` prop of the corresponding `Tab`. |
| `id` | `ReadSignal<Option<String>>` | `None` | The ID of the tab content element. |
| `class` | `Option<String>` | `None` | The class of the tab content element. |
| `index` | `ReadSignal<usize>` | `required` | The index of the tab content. This is used to define the focus order for keyboard navigation. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `TabsVariant` | `Default`, `Ghost` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-orientation` | Layout orientation (`horizontal` or `vertical`). |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |
| `data-variant` | Semantic visual variant (`default`, `primary`, `secondary`, `destructive`, `outline`, etc.). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="tab"`, `role="tablist"`, `role="tabpanel"`
- **ARIA Attributes:** `aria-controls`, `aria-labelledby`, `aria-orientation`, `aria-selected`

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
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Tabs`.
