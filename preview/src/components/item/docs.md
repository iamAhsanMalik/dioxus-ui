A versatile component for displaying content with media, title, description, and actions.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add item`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::item::{ItemGroup, ItemSeparator, Item, ItemMedia, ItemContent, ItemTitle, ItemDescription, ItemActions, ItemVariant, ItemSize, ItemMediaVariant};
```

## Component Structure

```rust
ItemGroup {
    Item {
        // Available variants: Default, Outline, Muted
        variant: ItemVariant::Outline,

        // Available sizes: Default, Sm
        size: ItemSize::Default,

        ItemHeader {
            "Optional header"
        }

        ItemMedia {
            // Media variants: Default, Icon, Image
            variant: ItemMediaVariant::Image,
            img { src: "/path/to/image.png", alt: "Description" }
        }

        ItemContent {
            ItemTitle { "Item title" }
            ItemDescription { "Detailed description that can span multiple lines." }
        }

        ItemActions {
            button { "Primary action" }
        }

        ItemFooter {
            "Optional footer"
        }
    }

    ItemSeparator {}

    Item {
        // ... next item in the group
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `ItemGroup` | `Inline props` | `ItemGroup` sub-component. |
| `ItemSeparator` | `Inline props` | `ItemSeparator` sub-component. |
| `Item` | `Inline props` | `Item` sub-component. |
| `ItemMedia` | `Inline props` | `ItemMedia` sub-component. |
| `ItemContent` | `Inline props` | `ItemContent` sub-component. |
| `ItemTitle` | `Inline props` | `ItemTitle` sub-component. |
| `ItemDescription` | `Inline props` | `ItemDescription` sub-component. |
| `ItemActions` | `Inline props` | `ItemActions` sub-component. |
| `ItemHeader` | `Inline props` | `ItemHeader` sub-component. |
| `ItemFooter` | `Inline props` | `ItemFooter` sub-component. |

## Props & API Reference

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `ItemVariant` | `Default`, `Outline`, `Muted` |
| `ItemSize` | `Default`, `Sm` |
| `ItemMediaVariant` | `Default`, `Icon`, `Image` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-size` | Size scale hook (`sm`, `md`, `lg`). |
| `data-variant` | Semantic visual variant (`default`, `primary`, `secondary`, `destructive`, `outline`, etc.). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="list"`
- **ARIA Attributes:** Standard accessible naming and focus attributes

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
