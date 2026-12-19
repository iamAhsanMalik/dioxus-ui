The `Collapsible` component allows users to create expandable sections that can be toggled open or closed. This is useful for displaying content in a compact manner, such as FAQs, menus, or any content that benefits from being hidden until needed.

> Built on the headless `dioxus_primitives::Collapsible` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add collapsible`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::collapsible::{Collapsible, CollapsibleTrigger, CollapsibleContent, CollapsibleItem, CollapsibleList};
```

## Component Structure

```rust
// The collapsible component must wrap all collapsible items.
Collapsible {
    // The trigger is used to expand or collapse the item.
    CollapsibleTrigger {}
    // The content that is shown when the item is expanded.
    CollapsibleContent {}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Collapsible` | `Collapsible::RootProps` | `Collapsible` sub-component. |
| `CollapsibleTrigger` | `Collapsible::TriggerProps` | `CollapsibleTrigger` sub-component. |
| `CollapsibleContent` | `Collapsible::PanelProps` | `CollapsibleContent` sub-component. |
| `CollapsibleItem` | `Inline props` | `CollapsibleItem` sub-component. |
| `CollapsibleList` | `Inline props` | `CollapsibleList` sub-component. |

## Props & API Reference

### `Collapsible`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `keep_mounted` | `ReadSignal<bool>` | `default` | Keep `Panel` mounted in the DOM when the collapsible is closed. This does not apply any special ARIA or other attributes. |
| `default_open` | `bool` | `default` | The default `open` state. This will be overridden if the component is controlled. |
| `disabled` | `ReadSignal<bool>` | `default` | The disabled state of the collapsible. |
| `open` | `ReadSignal<Option<bool>>` | `None` | The controlled `open` state of the collapsible. If this is provided, you must use `on_open_change`. |
| `on_open_change` | `Callback<bool>` | `default` | A callback for when the open state changes. The provided argument is a bool of whether the collapsible is open or closed. |
| `r#as` | `Option<Callback<Vec<Attribute>, Element>>` | `default` | Render the root element as a custom component/element. |

### `CollapsibleTrigger`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `r#as` | `Option<Callback<Vec<Attribute>, Element>>` | `default` | Render the trigger element as a custom component/element. |

### `CollapsibleContent`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `None` | The ID of the collapsible content element. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-open` | Present when the disclosure, overlay, or popup is open. |

## Accessibility & Keyboard

- **ARIA Roles:** Semantic native HTML roles
- **ARIA Attributes:** `aria-controls-id`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Collapsible`.
