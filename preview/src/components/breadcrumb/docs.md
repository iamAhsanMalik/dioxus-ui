Breadcrumbs show the current page hierarchy inside a `<nav aria-label="Breadcrumb">` landmark.

> Built on the headless `dioxus_primitives::Breadcrumb` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add breadcrumb`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Breadcrumb;
```

## Component Structure

```rust
Breadcrumb::Root {
    Breadcrumb::List {
        Breadcrumb::Item { Breadcrumb::Link { href: "/", "Home" } }
        Breadcrumb::Separator {}
        Breadcrumb::Item { Breadcrumb::Page { "Components" } }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Breadcrumb::Root` | `dioxus_primitives::Breadcrumb::RootProps` | `Breadcrumb::Root` sub-component. |
| `Breadcrumb::List` | `dioxus_primitives::Breadcrumb::ListProps` | `Breadcrumb::List` sub-component. |
| `Breadcrumb::Item` | `dioxus_primitives::Breadcrumb::ItemProps` | `Breadcrumb::Item` sub-component. |
| `Breadcrumb::Link` | `dioxus_primitives::Breadcrumb::LinkProps` | `Breadcrumb::Link` sub-component. |
| `Breadcrumb::Page` | `dioxus_primitives::Breadcrumb::PageProps` | `Breadcrumb::Page` sub-component. |
| `Breadcrumb::Separator` | `dioxus_primitives::Breadcrumb::SeparatorProps` | `Breadcrumb::Separator` sub-component. |
| `Breadcrumb::Ellipsis` | `dioxus_primitives::Breadcrumb::EllipsisProps` | `Breadcrumb::Ellipsis` sub-component. |

## Props & API Reference

### `Breadcrumb::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Breadcrumb"` | Accessible label for the `<nav>` landmark. Defaults to `"Breadcrumb"`. |

### `Breadcrumb::Link`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `href` | `Option<String>` | `default` | Destination URL for the breadcrumb link. |

### `Breadcrumb::Ellipsis`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `label` | `String` | `"More pages"` | Accessible label for collapsed breadcrumb segments. |

## Styling & Data Attributes

All component parts forward standard HTML `class` and `style` attributes, so you can compose them directly with Tailwind v4 utilities and `@theme inline` tokens (`bg-surface`, `border-border`, `text-foreground`, `text-foreground-muted`).

## Accessibility & Keyboard

- **ARIA Roles:** `role="link"`, `role="presentation"`
- **ARIA Attributes:** `aria-current`, `aria-disabled`, `aria-hidden`, `aria-label`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Breadcrumb`.
