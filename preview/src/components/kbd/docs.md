Kbd renders semantic `<kbd>` keyboard shortcut hints and grouped key chords.

> Built on the headless `dioxus_primitives::Kbd` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add kbd`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Kbd;
```

## Component Structure

```rust
Kbd::Group {
    Kbd::Root { "Ctrl" }
    Kbd::Root { "K" }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Kbd::Root` | `dioxus_primitives::Kbd::RootProps` | `Kbd::Root` sub-component. |
| `Kbd::Group` | `dioxus_primitives::Kbd::GroupProps` | `Kbd::Group` sub-component. |

## Props & API Reference

### `Kbd` (`dioxus_primitives::Kbd::RootProps`) & `KbdGroup` (`dioxus_primitives::Kbd::GroupProps`)

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `attributes` | `Vec<Attribute>` | `[]` | Standard HTML `GlobalAttributes` forwarded to the `<kbd>` (`Kbd`) or container (`KbdGroup`) element. |
| `children` | `Element` | Required | Key label text or grouped `Kbd` children. |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-kbd-group` | State or structural hook `data-kbd-group` applied by the primitive. |

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Kbd`.
