Bubble renders incoming and outgoing chat bubbles with avatars, headers, footers, variants, and typing indicators.

> Built on the headless `dioxus_primitives::Bubble` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add bubble`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::bubble::{Bubble, BubbleAvatar, BubbleHeader, BubbleContent, BubbleFooter, BubbleTyping, BubblePlacement, BubbleVariant};
```

## Component Structure

```rust
Bubble {
    placement: BubblePlacement::Start,
    BubbleHeader { "Assistant" }
    BubbleContent { "Hello! How can I help?" }
    BubbleFooter { "Just now" }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Bubble` | `BubblePrimitive::RootProps` | `Bubble` sub-component. |
| `BubbleAvatar` | `BubblePrimitive::AvatarProps` | `BubbleAvatar` sub-component. |
| `BubbleHeader` | `BubblePrimitive::HeaderProps` | `BubbleHeader` sub-component. |
| `BubbleContent` | `BubblePrimitive::ContentProps` | `BubbleContent` sub-component. |
| `BubbleFooter` | `BubblePrimitive::FooterProps` | `BubbleFooter` sub-component. |
| `BubbleTyping` | `BubblePrimitive::TypingProps` | `BubbleTyping` sub-component. |

## Props & API Reference

### `Bubble`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `placement` | `ReadSignal<BubblePlacement>` | `default` | Alignment of the bubble (`Start` or `End`). Defaults to `BubblePlacement::Start`. |
| `variant` | `ReadSignal<BubbleVariant>` | `default` | Visual surface style. Defaults to `BubbleVariant::Filled`. |
| `streaming` | `ReadSignal<bool>` | `default` | Whether the bubble content is actively streaming tokens. |

### `BubbleTyping`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `label` | `String` | `"Assistant is typing"` | Accessible status label announced to screen readers. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `BubblePlacement` | `Start`, `End` |
| `BubbleVariant` | `Filled`, `Outlined`, `Shadow`, `Borderless` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-bubble-avatar` | State or structural hook `data-bubble-avatar` applied by the primitive. |
| `data-bubble-content` | State or structural hook `data-bubble-content` applied by the primitive. |
| `data-bubble-dot` | State or structural hook `data-bubble-dot` applied by the primitive. |
| `data-bubble-footer` | State or structural hook `data-bubble-footer` applied by the primitive. |
| `data-bubble-header` | State or structural hook `data-bubble-header` applied by the primitive. |
| `data-bubble-root` | State or structural hook `data-bubble-root` applied by the primitive. |
| `data-bubble-typing` | State or structural hook `data-bubble-typing` applied by the primitive. |
| `data-placement` | Alignment or placement modifier (`start`, `end`, `top`, `bottom`). |
| `data-streaming` | State or structural hook `data-streaming` applied by the primitive. |
| `data-variant` | Semantic visual variant (`default`, `primary`, `secondary`, `destructive`, `outline`, etc.). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="article"`, `role="status"`
- **ARIA Attributes:** `aria-busy`, `aria-hidden`, `aria-label`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Bubble`.
