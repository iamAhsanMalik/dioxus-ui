Draggable and resizable CSS Grid widget board with keyboard arrow move and Shift+Arrow resize.

> Built on the headless `dioxus_primitives::GridLayout` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add grid_layout`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::GridLayout;
```

## Component Structure

```rust
rsx! {
    GridLayout::Root {
        GridLayout::Item { /* ... */ }
        GridLayout::Handle { /* ... */ }
        GridLayout::ResizeHandle { /* ... */ }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `GridLayout::Root` | `dioxus_primitives::GridLayout::RootProps` | `GridLayout::Root` sub-component. |
| `GridLayout::Item` | `dioxus_primitives::GridLayout::ItemProps` | `GridLayout::Item` sub-component. |
| `GridLayout::Handle` | `dioxus_primitives::GridLayout::HandleProps` | `GridLayout::Handle` sub-component. |
| `GridLayout::ResizeHandle` | `dioxus_primitives::GridLayout::ResizeHandleProps` | `GridLayout::ResizeHandle` sub-component. |

## Props & API Reference

### `GridLayout::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `columns` | `usize` | `12` | Number of equal-width grid columns. |
| `row_height` | `usize` | `96` | Height of each grid row in pixels. |
| `gap` | `usize` | `12` | Gap between grid tracks in pixels. |
| `default_items` | `Vec<GridItemRect>` | `default` | Initial widget placements. |
| `locked` | `ReadSignal<bool>` | `default` | Lock the grid to prevent moving or resizing items. |
| `on_layout_change` | `Option<Callback<Vec<GridItemRect>>>` | `default` | Callback invoked whenever a widget moves or resizes. |
| `aria_label` | `String` | `"Dashboard grid layout"` | Accessible label for the dashboard region. |

### `GridLayout::Item`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `String` | `required` | Unique widget id. |
| `default_col` | `usize` | `1` | Fallback 1-based column if not provided in `default_items`. |
| `default_row` | `usize` | `1` | Fallback 1-based row if not provided in `default_items`. |
| `default_col_span` | `usize` | `4` | Fallback column span. |
| `default_row_span` | `usize` | `2` | Fallback row span. |

### `GridLayout::Handle`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Move widget with arrow keys` | Accessible label describing keyboard move/resize instructions. |

### `GridLayout::ResizeHandle`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Resize widget"` | Accessible label for the resize control. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-active` | Present on the active navigation link, step, or item. |
| `data-col` | State or structural hook `data-col` applied by the primitive. |
| `data-col-span` | State or structural hook `data-col-span` applied by the primitive. |
| `data-columns` | State or structural hook `data-columns` applied by the primitive. |
| `data-grid-handle` | State or structural hook `data-grid-handle` applied by the primitive. |
| `data-grid-item` | State or structural hook `data-grid-item` applied by the primitive. |
| `data-grid-layout` | State or structural hook `data-grid-layout` applied by the primitive. |
| `data-grid-resize-handle` | State or structural hook `data-grid-resize-handle` applied by the primitive. |
| `data-locked` | State or structural hook `data-locked` applied by the primitive. |
| `data-row` | State or structural hook `data-row` applied by the primitive. |
| `data-row-span` | State or structural hook `data-row-span` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="region"`
- **ARIA Attributes:** `aria-label`

| Key | Action |
| :--- | :--- |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `ArrowRight` | Moves focus right, expands branches, or increments numeric controls. |
| `ArrowLeft` | Moves focus left, collapses branches, or decrements numeric controls. |

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::GridLayout`.
