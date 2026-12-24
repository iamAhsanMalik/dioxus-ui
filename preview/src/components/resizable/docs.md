Resizable splits layouts into adjustable panels with both pointer-drag and keyboard arrow resizing.

> Built on the headless `dioxus_primitives::Resizable` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add resizable`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Resizable;
use dioxus_components::resizable::Orientation;
```

## Component Structure

```rust
Resizable::Group {
    Resizable::Panel { index: 0, "Left" }
    Resizable::Handle { index: 0 }
    Resizable::Panel { index: 1, "Right" }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Resizable::Group` | `dioxus_primitives::Resizable::GroupProps` | `Resizable::Group` sub-component. |
| `Resizable::Panel` | `dioxus_primitives::Resizable::PanelProps` | `Resizable::Panel` sub-component. |
| `Resizable::Handle` | `dioxus_primitives::Resizable::HandleProps` | `Resizable::Handle` sub-component. |

## Props & API Reference

### `Resizable::Group`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `orientation` | `ReadSignal<Orientation>` | `default` | Horizontal or vertical panel layout (defaults to `Orientation::Horizontal`). |
| `default_sizes` | `Vec<f64>` | `default` | Optional initial panel percentage sizes (e.g. `vec![30.0, 70.0]`). |
| `on_layout_change` | `Callback<Vec<f64>>` | `default` | Called whenever panel percentage sizes change. |

### `Resizable::Panel`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `usize` | `required` | Zero-based index of this panel inside `Group`. |
| `default_size` | `f64` | `50.0` | Default percentage size (0.0..=100.0). |
| `min_size` | `f64` | `5.0` | Minimum percentage size (defaults to `5.0`). |
| `max_size` | `f64` | `95.0` | Maximum percentage size (defaults to `95.0`). |

### `Resizable::Handle`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `index` | `usize` | `required` | Index of the panel immediately before this resize handle. |
| `step` | `f64` | `5.0` | Keyboard step delta in percentage points (defaults to `5.0`). |
| `disabled` | `ReadSignal<bool>` | `default` | Whether resizing via this handle is disabled. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `Orientation` | `Horizontal`, `Vertical` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-orientation` | Layout orientation (`horizontal` or `vertical`). |
| `data-panel` | State or structural hook `data-panel` applied by the primitive. |
| `data-panel-group` | State or structural hook `data-panel-group` applied by the primitive. |
| `data-panel-handle` | State or structural hook `data-panel-handle` applied by the primitive. |
| `data-panel-index` | State or structural hook `data-panel-index` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="separator"`
- **ARIA Attributes:** `aria-disabled`, `aria-valuemax`, `aria-valuemin`, `aria-valuenow`

| Key | Action |
| :--- | :--- |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `ArrowRight` | Moves focus right, expands branches, or increments numeric controls. |
| `ArrowLeft` | Moves focus left, collapses branches, or decrements numeric controls. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Resizable`.
