The card component is a flexible container for grouping related content and actions. It provides a structured layout with optional header, content, and footer sections.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add card`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Card;
```

## Component Structure

```rust
// The Card component must wrap all card elements.
Card::Root {
    // CardHeader contains the title, description, and optional action.
    Card::Header {
        // CardTitle displays the main heading.
        Card::Title { "Card Title" }
        // CardDescription provides supporting text.
        Card::Description { "Card description goes here." }
        // CardAction positions action elements (e.g., buttons) in the header.
        Card::Action {
            Button { "Action" }
        }
    }
    // CardContent holds the main body content.
    Card::Content {
        p { "Main content of the card." }
    }
    // CardFooter contains footer actions or information.
    Card::Footer {
        Button { "Submit" }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Card::Root` | `Inline props` | `Card::Root` sub-component. |
| `Card::Header` | `Inline props` | `Card::Header` sub-component. |
| `Card::Title` | `Inline props` | `Card::Title` sub-component. |
| `Card::Description` | `Inline props` | `Card::Description` sub-component. |
| `Card::Action` | `Inline props` | `Card::Action` sub-component. |
| `Card::Content` | `Inline props` | `Card::Content` sub-component. |
| `Card::Footer` | `Inline props` | `Card::Footer` sub-component. |

## Props & API Reference

### `Card`, `CardHeader`, `CardTitle`, `CardDescription`, `CardAction`, `CardContent`, `CardFooter`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `attributes` | `Vec<Attribute>` | `[]` | Standard HTML `GlobalAttributes` (`class`, `style`, `id`, `aria-*`, `data-*`) forwarded to the underlying `div`. |
| `children` | `Element` | Required | Child content rendered inside the card slot. |

## Styling & Data Attributes

All component parts forward standard HTML `class` and `style` attributes, so you can compose them directly with Tailwind v4 utilities and `@theme inline` tokens (`bg-surface`, `border-border`, `text-foreground`, `text-foreground-muted`).

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
