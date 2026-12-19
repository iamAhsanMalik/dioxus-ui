The pagination component provides navigational controls for paged content. It exposes a consistent structure for previous/next actions, individual page links, and an optional ellipsis for truncated ranges.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add pagination`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::pagination::{Pagination, PaginationContent, PaginationItem, PaginationLink, PaginationPrevious, PaginationNext, PaginationEllipsis, PaginationLinkSize, PaginationLinkKind};
```

## Component Structure

```rust
// The Pagination component wraps the entire control.
Pagination {
    // PaginationContent groups all items in a horizontal list.
    PaginationContent {
        // PaginationItem is the container for a single pagination element.
        // Use one item at a time and swap the inner component as needed.
        PaginationItem {
            // PaginationPrevious renders a previous-page link.
            // - Set href to your previous page url.
            PaginationPrevious { href: "#" }

            // PaginationLink renders a numbered page link.
            // - is_active marks the current page.
            // - href sets the target page.
            PaginationLink { href: "#", is_active: true, "2" }

            // PaginationEllipsis indicates truncated pages.
            PaginationEllipsis {}

            // PaginationNext renders a next-page link.
            // - Set href to your next page url.
            PaginationNext { href: "#" }
        }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Pagination` | `Inline props` | `Pagination` sub-component. |
| `PaginationContent` | `Inline props` | `PaginationContent` sub-component. |
| `PaginationItem` | `Inline props` | `PaginationItem` sub-component. |
| `PaginationLink` | `PaginationLinkProps` | `PaginationLink` sub-component. |
| `PaginationPrevious` | `Inline props` | `PaginationPrevious` sub-component. |
| `PaginationNext` | `Inline props` | `PaginationNext` sub-component. |
| `PaginationEllipsis` | `Inline props` | `PaginationEllipsis` sub-component. |

## Props & API Reference

### `PaginationLink`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `is_active` | `bool` | `default` | — |
| `size` | `PaginationLinkSize` | `default` | — |
| `data_kind` | `Option<PaginationLinkKind>` | `default` | — |

### `PaginationPrevious`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `onclick` | `Option<EventHandler<MouseEvent>>` | `None` | — |
| `onmousedown` | `Option<EventHandler<MouseEvent>>` | `None` | — |
| `onmouseup` | `Option<EventHandler<MouseEvent>>` | `None` | — |

### `PaginationNext`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `onclick` | `Option<EventHandler<MouseEvent>>` | `None` | — |
| `onmousedown` | `Option<EventHandler<MouseEvent>>` | `None` | — |
| `onmouseup` | `Option<EventHandler<MouseEvent>>` | `None` | — |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `PaginationLinkSize` | `Icon`, `Default` |
| `PaginationLinkKind` | `Previous`, `Next` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-active` | Present on the active navigation link, step, or item. |
| `data-kind` | Active chart visualization type (`area`, `line`, `bar`, `pie`, `candlestick`, etc.). |
| `data-size` | Size scale hook (`sm`, `md`, `lg`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="navigation"`
- **ARIA Attributes:** `aria-current`, `aria-hidden`, `aria-label`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
