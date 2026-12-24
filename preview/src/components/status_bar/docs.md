StatusBar provides an IDE/desktop-style bottom bar with `Start`, `Center`, and `End` aligned sections.

> Built on the headless `dioxus_primitives::StatusBar` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add status_bar`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::StatusBar;
use dioxus_components::status_bar::StatusSectionAlign;
```

## Component Structure

```rust
StatusBar::Root {
    StatusBar::Section {
        align: StatusSectionAlign::Start,
        StatusBar::Item { "main" }
    }
    StatusBar::Separator {}
    StatusBar::Section {
        align: StatusSectionAlign::End,
        StatusBar::Item { "UTF-8" }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `StatusBar::Root` | `dioxus_primitives::StatusBar::RootProps` | `StatusBar::Root` sub-component. |
| `StatusBar::Section` | `dioxus_primitives::StatusBar::SectionProps` | `StatusBar::Section` sub-component. |
| `StatusBar::Item` | `dioxus_primitives::StatusBar::ItemProps` | `StatusBar::Item` sub-component. |
| `StatusBar::Separator` | `dioxus_primitives::StatusBar::SeparatorProps` | `StatusBar::Separator` sub-component. |

## Props & API Reference

### `StatusBar::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Status bar"` | Accessible label for the status bar landmark. |

### `StatusBar::Section`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `align` | `StatusSectionAlign` | `default` | Region alignment (`Start`, `Center`, or `End`). |

### `StatusBar::Item`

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
