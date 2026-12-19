StatusBar provides an IDE/desktop-style bottom bar with `Start`, `Center`, and `End` aligned sections.

> Built on the headless `dioxus_primitives::StatusBar` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add status_bar`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::status_bar::{StatusBar, StatusBarSection, StatusBarItem, StatusBarSeparator, StatusSectionAlign};
```

## Component Structure

```rust
StatusBar {
    StatusBarSection {
        align: StatusSectionAlign::Start,
        StatusBarItem { "main" }
    }
    StatusBarSeparator {}
    StatusBarSection {
        align: StatusSectionAlign::End,
        StatusBarItem { "UTF-8" }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `StatusBar` | `StatusBarPrimitive::RootProps` | `StatusBar` sub-component. |
| `StatusBarSection` | `StatusBarPrimitive::SectionProps` | `StatusBarSection` sub-component. |
| `StatusBarItem` | `StatusBarPrimitive::ItemProps` | `StatusBarItem` sub-component. |
| `StatusBarSeparator` | `StatusBarPrimitive::SeparatorProps` | `StatusBarSeparator` sub-component. |

## Props & API Reference

### `StatusBar`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Status bar"` | Accessible label for the status bar landmark. |

### `StatusBarSection`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `align` | `StatusSectionAlign` | `default` | Region alignment (`Start`, `Center`, or `End`). |

### `StatusBarItem`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `onclick` | `Option<EventHandler<MouseEvent>>` | `default` | Optional click handler; renders a `<button>` when provided, otherwise a `<span>`. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `StatusSectionAlign` | `Start`, `Center`, `End` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-align` | Resolved alignment relative to the anchor (`start`, `center`, `end`). |
| `data-interactive` | State or structural hook `data-interactive` applied by the primitive. |
| `data-status-bar` | State or structural hook `data-status-bar` applied by the primitive. |
| `data-status-item` | State or structural hook `data-status-item` applied by the primitive. |
| `data-status-section` | State or structural hook `data-status-section` applied by the primitive. |
| `data-status-separator` | State or structural hook `data-status-separator` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="separator"`, `role="status"`
- **ARIA Attributes:** `aria-hidden`, `aria-label`, `aria-orientation`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::StatusBar`.
