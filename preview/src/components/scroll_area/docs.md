The ScrollArea component is used to create a scrollable container for its children. It can be used to enable scrolling for content that overflows the available space.

> Built on the headless `dioxus_primitives::ScrollArea` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add scroll_area`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::scroll_area::{ScrollArea};
```

## Component Structure

```rust
// The ScrollArea component wraps all scrollable content.
ScrollArea {
    // The direction in which the scroll area can scroll. Can be one of Horizontal, Vertical, or Both.
    scroll_direction: ScrollDirection::Vertical,
    // The content of the scrollable area
    {children}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `ScrollArea` | `ScrollArea::RootProps` | `ScrollArea` sub-component. |

## Props & API Reference

### `ScrollArea`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `direction` | `ReadSignal<ScrollDirection>` | `default` | The scroll direction. |
| `always_show_scrollbars` | `ReadSignal<bool>` | `default` | Whether the scrollbars should be always visible. |
| `scroll_type` | `ReadSignal<ScrollType>` | `default` | The scroll type. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `ScrollDirection` | `Vertical`, `Horizontal`, `Both` |
| `ScrollType` | `Auto`, `Always`, `Hidden` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-scroll-direction` | State or structural hook `data-scroll-direction` applied by the primitive. |

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::ScrollArea`.
