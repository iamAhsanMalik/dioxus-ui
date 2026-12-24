DescriptionList renders structured key-value pairs using semantic `<dl>`, `<dt>`, and `<dd>` elements.

> Built on the headless `dioxus_primitives::DescriptionList` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add description_list`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::DescriptionList;
```

## Component Structure

```rust
DescriptionList::Root {
    columns: 2,
    bordered: true,
    DescriptionList::Item {
        DescriptionList::Term { "Runtime" }
        DescriptionList::Details { "Dioxus 0.8" }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `DescriptionList::Root` | `dioxus_primitives::DescriptionList::RootProps` | `DescriptionList::Root` sub-component. |
| `DescriptionList::Item` | `dioxus_primitives::DescriptionList::ItemProps` | `DescriptionList::Item` sub-component. |
| `DescriptionList::Term` | `dioxus_primitives::DescriptionList::TermProps` | `DescriptionList::Term` sub-component. |
| `DescriptionList::Details` | `dioxus_primitives::DescriptionList::DetailsProps` | `DescriptionList::Details` sub-component. |

## Props & API Reference

### `DescriptionList::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `columns` | `usize` | `1` | Optional number of columns exposed via `data-columns` and `--dx-dl-columns`. |
| `bordered` | `bool` | `default` | Render visual borders between rows/items (`data-bordered`). |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-bordered` | State or structural hook `data-bordered` applied by the primitive. |
| `data-columns` | State or structural hook `data-columns` applied by the primitive. |
| `data-dl-details` | State or structural hook `data-dl-details` applied by the primitive. |
| `data-dl-item` | State or structural hook `data-dl-item` applied by the primitive. |
| `data-dl-root` | State or structural hook `data-dl-root` applied by the primitive. |
| `data-dl-term` | State or structural hook `data-dl-term` applied by the primitive. |

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::DescriptionList`.
