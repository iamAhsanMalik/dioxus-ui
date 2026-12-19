The Toggle component is used to create a toggle button that can be pressed or unpressed. It is useful for creating a binary option, such as enabling or disabling a feature.

> Built on the headless `dioxus_primitives::Toggle` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add toggle`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::toggle::{Toggle};
```

## Component Structure

```rust
// The Toggle component is used to create a toggle button that can be pressed or unpressed.
Toggle {
    // The contents of the toggle button.
    "Bold",
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Toggle` | `Toggle::RootProps` | `Toggle` sub-component. |

## Props & API Reference

### `Toggle`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `pressed` | `ReadSignal<Option<bool>>` | `None` | The controlled pressed state of the toggle. |
| `default_pressed` | `bool` | `default` | The default pressed state when uncontrolled. |
| `disabled` | `ReadSignal<bool>` | `default` | Whether the toggle is disabled. |
| `on_pressed_change` | `Callback<bool>` | `default` | Callback fired when the pressed state changes. |
| `onmounted` | `Callback<Event<MountedData>>` | `default` | Callback fired when the toggle is mounted. |
| `onfocus` | `Callback<Event<FocusData>>` | `default` | Callback fired when the toggle receives focus. |
| `onkeydown` | `Callback<Event<KeyboardData>>` | `default` | Callback fired when a key is pressed on the toggle. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** Semantic native HTML roles
- **ARIA Attributes:** `aria-pressed`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Toggle`.
