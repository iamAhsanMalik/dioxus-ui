A versatile component for displaying content with media, title, description, and actions.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add item`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Item;
use dioxus_components::item::{ItemVariant, ItemSize, ItemMediaVariant};
```

## Component Structure

```rust
Item::Group {
    Item::Root {
        // Available variants: Default, Outline, Muted
        variant: ItemVariant::Outline,

        // Available sizes: Default, Sm
        size: ItemSize::Default,

        Item::Header {
            "Optional header"
        }

        Item::Media {
            // Media variants: Default, Icon, Image
            variant: ItemMediaVariant::Image,
            img { src: "/path/to/image.png", alt: "Description" }
        }

        Item::Content {
            Item::Title { "Item title" }
            Item::Description { "Detailed description that can span multiple lines." }
        }

        Item::Actions {
            button { "Primary action" }
        }

        Item::Footer {
            "Optional footer"
        }
    }

    Item::Separator {}

    Item::Root {
        // ... next item in the group
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Item::Group` | `Inline props` | `Item::Group` sub-component. |
| `Item::Separator` | `Inline props` | `Item::Separator` sub-component. |
| `Item::Root` | `Inline props` | `Item::Root` sub-component. |
| `Item::Media` | `Inline props` | `Item::Media` sub-component. |
| `Item::Content` | `Inline props` | `Item::Content` sub-component. |
| `Item::Title` | `Inline props` | `Item::Title` sub-component. |
| `Item::Description` | `Inline props` | `Item::Description` sub-component. |
| `Item::Actions` | `Inline props` | `Item::Actions` sub-component. |
| `Item::Header` | `Inline props` | `Item::Header` sub-component. |
| `Item::Footer` | `Inline props` | `Item::Footer` sub-component. |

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
