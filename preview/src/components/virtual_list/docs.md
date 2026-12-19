The VirtualList component virtualizes large lists by rendering only visible rows plus a buffer. It is useful for long, dynamic-height datasets where rendering every row at once would be expensive.

> Built on the headless `dioxus_primitives::VirtualList` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add virtual_list`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::virtual_list::{VirtualList};
```

## Component Structure

```rust
VirtualList {
    // Total number of items.
    count: 2000usize,
    // Render buffer (approximate row count) above and below viewport.
    buffer: 8usize,
    // Row renderer callback receives the absolute index.
    render_item: move |idx: usize| rsx! {
        article { key: "{idx}", "{rows[idx].title}" }
    },
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `VirtualList` | `dioxus_primitives::VirtualList::RootProps` | Styled wrapper around the primitive `VirtualList`. |

## Props & API Reference

### `VirtualList`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `count` | `ReadSignal<usize>` | `required` | The total number of items in the list. |
| `buffer` | `ReadSignal<usize>` | `8` | The amount of render buffer (in estimated row counts) above and below the viewport. |
| `estimate_size` | `Option<Callback<usize, u32>>` | `None` | Estimates the height of an item by index (used before measurement). For best scrollbar stability, return values close to actual heights. If not provided, uses adaptive estimation based on measured items. |
| `render_item` | `Callback<usize, Element>` | `None` | Renders a single item by its absolute index. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-virtual-index` | State or structural hook `data-virtual-index` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="list"`, `role="listitem"`
- **ARIA Attributes:** Standard accessible naming and focus attributes

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::VirtualList`.
