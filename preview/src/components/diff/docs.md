Diff computes pure-Rust line-level diffs and toggles seamlessly between Unified and Split views.

> Built on the headless `dioxus_primitives::Diff` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add diff`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Diff;
use dioxus_components::diff::{DiffMode, DiffLineKind};
```

## Component Structure

```rust
Diff::Root {
    original,
    modified,
    Diff::Header {
        Diff::Title { "main.rs" }
        Diff::Stats {}
        Diff::ModeToggle {}
    }
    Diff::Body {}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Diff::Root` | `dioxus_primitives::Diff::RootProps` | `Diff::Root` sub-component. |
| `Diff::Header` | `dioxus_primitives::Diff::HeaderProps` | `Diff::Header` sub-component. |
| `Diff::Title` | `dioxus_primitives::Diff::TitleProps` | `Diff::Title` sub-component. |
| `Diff::Stats` | `dioxus_primitives::Diff::StatsProps` | `Diff::Stats` sub-component. |
| `Diff::ModeToggle` | `dioxus_primitives::Diff::ModeToggleProps` | `Diff::ModeToggle` sub-component. |
| `Diff::Body` | `dioxus_primitives::Diff::BodyProps` | `Diff::Body` sub-component. |

## Props & API Reference

### `Diff::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `original` | `ReadSignal<String>` | `required` | Original (left/before) text. |
| `modified` | `ReadSignal<String>` | `required` | Modified (right/after) text. |
| `mode` | `ReadSignal<Option<DiffMode>>` | `default` | Controlled display mode (`Unified` or `Split`). |
| `default_mode` | `DiffMode` | `default` | Initial display mode when uncontrolled. |
| `on_mode_change` | `Callback<DiffMode>` | `default` | Callback invoked when the display mode changes. |
| `aria_label` | `String` | `"Code diff"` | Accessible label for the diff region. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `DiffMode` | `Unified`, `Split` |
| `DiffLineKind` | `Context`, `Added`, `Removed` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-added` | State or structural hook `data-added` applied by the primitive. |
| `data-diff-added` | State or structural hook `data-diff-added` applied by the primitive. |
| `data-diff-body` | State or structural hook `data-diff-body` applied by the primitive. |
| `data-diff-cell` | State or structural hook `data-diff-cell` applied by the primitive. |
| `data-diff-code` | State or structural hook `data-diff-code` applied by the primitive. |
| `data-diff-header` | State or structural hook `data-diff-header` applied by the primitive. |
| `data-diff-line` | State or structural hook `data-diff-line` applied by the primitive. |
| `data-diff-ln` | State or structural hook `data-diff-ln` applied by the primitive. |
| `data-diff-mode-toggle` | State or structural hook `data-diff-mode-toggle` applied by the primitive. |
| `data-diff-prefix` | State or structural hook `data-diff-prefix` applied by the primitive. |
| `data-diff-removed` | State or structural hook `data-diff-removed` applied by the primitive. |
| `data-diff-root` | State or structural hook `data-diff-root` applied by the primitive. |
| `data-diff-split-row` | State or structural hook `data-diff-split-row` applied by the primitive. |
| `data-diff-stats` | State or structural hook `data-diff-stats` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="region"`
- **ARIA Attributes:** `aria-label`, `aria-pressed`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Diff`.
