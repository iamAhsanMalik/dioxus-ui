The Label component is used to provide a label for form elements, enhancing accessibility and usability. It is typically used in conjunction with form controls like inputs, selects, and textareas.

> Built on the headless `dioxus_primitives::Label` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add label`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::label::{Label};
```

## Component Structure

```rust
Label {
    html_for: "id", // The ID of the form control this label is associated with
}
button {
    id: "id", // The ID of the labeled element
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Label` | `Label::RootProps` | `Label` sub-component. |

## Props & API Reference

### `Label`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `html_for` | `ReadSignal<String>` | `required` | The id of the element that this label is associated with |

## Styling & Data Attributes

All component parts forward standard HTML `class` and `style` attributes, so you can compose them directly with Tailwind v4 utilities and `@theme inline` tokens (`bg-surface`, `border-border`, `text-foreground`, `text-foreground-muted`).

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Label`.
