The Combobox component is an autocomplete input with a filterable popup list.

Filtering preserves the order defined by the rendered `ComboboxOption` elements and their `index`
props. If you want query-dependent ranking, control `query`, sort your item data in user code,
render the options in that sorted order, and assign indexes from the sorted list.

> Built on the headless `dioxus_primitives::Combobox` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add combobox`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::combobox::{Combobox, ComboboxEmpty, ComboboxOption};
```

## Component Structure

```rust
let mut value = use_signal(|| None::<String>);
let mut query = use_signal(String::new);

Combobox::<String> {
    value: Some(value.into()),
    on_value_change: move |next: Option<String>| {
        value.set(next);
    },
    query: Some(query()),
    on_query_change: move |next| query.set(next),
    placeholder: "Select framework...",
    aria_label: "Select framework",
    list_aria_label: "Frameworks",
    ComboboxEmpty { "No framework found." }
    ComboboxOption::<String> {
        index: 0usize,
        value: "next".to_string(),
        text_value: "Next.js",
        "Next.js"
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Combobox` | `ComboboxProps` | `Combobox` sub-component. |
| `ComboboxEmpty` | `Combobox::EmptyProps` | `ComboboxEmpty` sub-component. |
| `ComboboxOption` | `Combobox::ItemProps` | `ComboboxOption` sub-component. |

## Props & API Reference

### `Combobox`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `value` | `Option<ReadSignal<Option<T>>>` | `default` | — |
| `default_value` | `Option<T>` | `default` | — |
| `on_value_change` | `Callback<Option<T>>` | `default` | — |
| `disabled` | `ReadSignal<bool>` | `default` | — |
| `open` | `ReadSignal<Option<bool>>` | `default` | — |
| `default_open` | `ReadSignal<bool>` | `default` | — |
| `on_open_change` | `Callback<bool>` | `default` | — |
| `query` | `ReadSignal<Option<String>>` | `default` | — |
| `default_query` | `ReadSignal<String>` | `default` | — |
| `on_query_change` | `Callback<String>` | `default` | — |
| `roving_loop` | `ReadSignal<bool>` | `true` | — |
| `filter` | `Callback<(String, String), bool>` | `Callback::new(\|(q, t): (String, String)\| default_combobox_filter(&q, &t))` | — |
| `placeholder` | `ReadSignal<String>` | `default` | — |
| `aria_label` | `Option<String>` | `default` | — |
| `list_aria_label` | `Option<String>` | `default` | — |

## Styling & Data Attributes

All component parts forward standard HTML `class` and `style` attributes, so you can compose them directly with Tailwind v4 utilities and `@theme inline` tokens (`bg-surface`, `border-border`, `text-foreground`, `text-foreground-muted`).

## Accessibility & Keyboard

- **ARIA Roles:** Semantic native HTML roles
- **ARIA Attributes:** `aria-label`, `aria-roledescription`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Combobox`.
