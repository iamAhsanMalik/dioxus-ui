The accordion component is used to display collapsible content panels for presenting information in a limited amount of space. It allows users to expand and collapse sections to view more or less content.

> Built on the headless `dioxus_primitives::Accordion` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add accordion`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::accordion::{Accordion, AccordionItem, AccordionTrigger, AccordionContent};
```

## Component Structure

```rust
// The accordion component must wrap all accordion items.
Accordion {
    // Each accordion item contains both a trigger and the expanded contents of the item.
    AccordionItem {
        // Each item must have an index starting from 0 to control where the item is placed.
        index: 0,
        // The trigger is used to expand or collapse the item.
        AccordionTrigger {}
        // The content that is shown when the item is expanded.
        AccordionContent {}
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Accordion` | `Accordion::RootProps` | `Accordion` sub-component. |
| `AccordionItem` | `Accordion::ItemProps` | `AccordionItem` sub-component. |
| `AccordionTrigger` | `Accordion::TriggerProps` | `AccordionTrigger` sub-component. |
| `AccordionContent` | `Accordion::PanelProps` | `AccordionContent` sub-component. |

## Props & API Reference

### `Accordion`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `Option<String>` | `None` | The id of the accordion root element. |
| `allow_multiple_open` | `ReadSignal<bool>` | `default` | Whether multiple accordion items are allowed to be open at once. Defaults to false. |
| `disabled` | `ReadSignal<bool>` | `default` | Set whether the accordion is disabled. |
| `collapsible` | `ReadSignal<bool>` | `true` | Whether the accordion can be fully collapsed. Setting this to true will allow all accordion items to close. Defaults to true. |
| `horizontal` | `ReadSignal<bool>` | `default` | Whether the accordion is horizontal. Settings this to true will use left/right keybinds for navigation instead of up/down. Defaults to false. |

### `AccordionItem`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the accordion item is disabled. |
| `default_open` | `bool` | `default` | Whether this accordion item should be opened by default. |
| `on_change` | `Callback<bool, ()>` | `default` | Callback for when the accordion's open/closed state changes. The new value is provided. |
| `on_trigger_click` | `Callback` | `default` | Callback for when the trigger is clicked. |
| `index` | `usize` | `required` | The index of the accordion item within the `Root`. This is required to implement keyboard navigation and focus management. |

### `AccordionTrigger`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `Option<String>` | `None` | THe id of the accordion trigger element. |

### `AccordionContent`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `None` | The id of the accordion content element. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-open` | Present when the disclosure, overlay, or popup is open. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="region"`
- **ARIA Attributes:** `aria-controls`, `aria-expanded`, `aria-labelledby`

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
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Accordion`.
