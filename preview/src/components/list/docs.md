Sectioned, searchable list with headers, footers, and WAI-ARIA listbox selection.

> Built on the headless `dioxus_primitives::List` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add list`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::List;
```

## Component Structure

```rust
rsx! {
    List::Root {
        List::Search { /* ... */ }
        List::Content { /* ... */ }
        List::Section { /* ... */ }
        List::SectionHeader { /* ... */ }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `List::Root` | `dioxus_primitives::List::RootProps` | `List::Root` sub-component. |
| `List::Search` | `dioxus_primitives::List::SearchProps` | `List::Search` sub-component. |
| `List::Content` | `dioxus_primitives::List::ContentProps` | `List::Content` sub-component. |
| `List::Section` | `dioxus_primitives::List::SectionProps` | `List::Section` sub-component. |
| `List::SectionHeader` | `dioxus_primitives::List::SectionHeaderProps` | `List::SectionHeader` sub-component. |
| `List::SectionFooter` | `dioxus_primitives::List::SectionFooterProps` | `List::SectionFooter` sub-component. |
| `List::Item` | `dioxus_primitives::List::ItemProps` | `List::Item` sub-component. |
| `List::Empty` | `dioxus_primitives::List::EmptyProps` | `List::Empty` sub-component. |

## Props & API Reference

### `List::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `default_value` | `Option<String>` | `default` | Initial selected item value. |
| `default_query` | `String` | `default` | Initial search filter text. |
| `on_select` | `Option<Callback<String>>` | `default` | Callback invoked whenever an item is selected. |

### `List::Search`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `placeholder` | `String` | `"Filter items..."` | Placeholder text. |
| `aria_label` | `String` | `"Filter list"` | Accessible label for the search box. |

### `List::Content`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"List items"` | Accessible label for the `listbox`. |

### `List::Section`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `String` | `required` | Unique section identifier. |

### `List::Item`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `String` | `required` | Unique item value emitted on selection. |
| `keywords` | `String` | `default` | Additional searchable text matched by `Search`. |
| `disabled` | `bool` | `default` | Disable selection for this item. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-disabled` | Present when the control or item is disabled. |
| `data-list` | State or structural hook `data-list` applied by the primitive. |
| `data-list-content` | State or structural hook `data-list-content` applied by the primitive. |
| `data-list-empty` | State or structural hook `data-list-empty` applied by the primitive. |
| `data-list-item` | State or structural hook `data-list-item` applied by the primitive. |
| `data-list-search` | State or structural hook `data-list-search` applied by the primitive. |
| `data-list-section` | State or structural hook `data-list-section` applied by the primitive. |
| `data-list-section-footer` | State or structural hook `data-list-section-footer` applied by the primitive. |
| `data-list-section-header` | State or structural hook `data-list-section-header` applied by the primitive. |
| `data-query` | State or structural hook `data-query` applied by the primitive. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="group"`, `role="listbox"`, `role="option"`, `role="presentation"`, `role="searchbox"`, `role="status"`
- **ARIA Attributes:** `aria-disabled`, `aria-label`, `aria-selected`

| Key | Action |
| :--- | :--- |
| `Enter` | Activates the focused control, selects the highlighted item, or commits inline edits. |

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::List`.
