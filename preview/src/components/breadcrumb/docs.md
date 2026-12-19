Breadcrumbs show the current page hierarchy inside a `<nav aria-label="Breadcrumb">` landmark.

> Built on the headless `dioxus_primitives::Breadcrumb` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add breadcrumb`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::breadcrumb::{Breadcrumb, BreadcrumbList, BreadcrumbItem, BreadcrumbLink, BreadcrumbPage, BreadcrumbSeparator, BreadcrumbEllipsis};
```

## Component Structure

```rust
Breadcrumb {
    BreadcrumbList {
        BreadcrumbItem { BreadcrumbLink { href: "/", "Home" } }
        BreadcrumbSeparator {}
        BreadcrumbItem { BreadcrumbPage { "Components" } }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Breadcrumb` | `BreadcrumbPrimitive::RootProps` | `Breadcrumb` sub-component. |
| `BreadcrumbList` | `BreadcrumbPrimitive::ListProps` | `BreadcrumbList` sub-component. |
| `BreadcrumbItem` | `BreadcrumbPrimitive::ItemProps` | `BreadcrumbItem` sub-component. |
| `BreadcrumbLink` | `BreadcrumbPrimitive::LinkProps` | `BreadcrumbLink` sub-component. |
| `BreadcrumbPage` | `BreadcrumbPrimitive::PageProps` | `BreadcrumbPage` sub-component. |
| `BreadcrumbSeparator` | `BreadcrumbPrimitive::SeparatorProps` | `BreadcrumbSeparator` sub-component. |
| `BreadcrumbEllipsis` | `BreadcrumbPrimitive::EllipsisProps` | `BreadcrumbEllipsis` sub-component. |

## Props & API Reference

### `Breadcrumb`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Breadcrumb"` | Accessible label for the `<nav>` landmark. Defaults to `"Breadcrumb"`. |

### `BreadcrumbLink`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `href` | `Option<String>` | `default` | Destination URL for the breadcrumb link. |

### `BreadcrumbEllipsis`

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
