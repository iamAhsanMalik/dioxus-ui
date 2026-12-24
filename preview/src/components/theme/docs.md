ThemeProvider manages Light, Dark, and System theme modes with `data-theme` synchronization and typed `web_sys` storage persistence.

> Built on the headless `dioxus_primitives::Theme` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add theme`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Theme;
use dioxus_components::theme::ThemeMode;
```

## Component Structure

```rust
Theme::Provider {
    default_mode: ThemeMode::Light,
    Theme::Toggle { "Toggle theme" }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Theme::Provider` | `dioxus_primitives::Theme::ProviderProps` | `Theme::Provider` sub-component. |
| `Theme::Toggle` | `dioxus_primitives::Theme::ToggleProps` | `Theme::Toggle` sub-component. |

## Props & API Reference

### `Theme::Provider`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `mode` | `ReadSignal<Option<ThemeMode>>` | `default` | Controlled theme mode. |
| `default_mode` | `ThemeMode` | `default` | Initial theme mode when uncontrolled. Defaults to `ThemeMode::System`. |
| `on_mode_change` | `Callback<ThemeMode>` | `default` | Callback invoked when the theme mode changes. |
| `persist_key` | `Option<&'static str>` | `default` | Optional `localStorage` key for persisting the user's chosen theme. |
| `sync_document` | `ReadSignal<bool>` | `true` | Whether to synchronize `data-theme` onto the document root (`<html>`). Set to `false` for locally scoped theme preview surfaces. |

### `Theme::Toggle`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `cycle_system` | `bool` | `default` | When `true`, cycles `Light -> Dark -> System`; otherwise toggles `Light <-> Dark`. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `ThemeMode` | `System`, `Light`, `Dark` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-theme` | State or structural hook `data-theme` applied by the primitive. |
| `data-theme-mode` | State or structural hook `data-theme-mode` applied by the primitive. |
| `data-theme-toggle` | State or structural hook `data-theme-toggle` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** Semantic native HTML roles
- **ARIA Attributes:** `aria-label`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Theme`.
