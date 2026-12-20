The sheet component is a panel that slides in from the edge of the screen. It can be used to display additional content, forms, or navigation menus without leaving the current page.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add sheet`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Sheet;
use dioxus_components::sheet::SheetSide;
```

## Component Structure

```rust
Sheet::Root {
    open: open(),
    // Which edge to slide in from. Available sides: Top, Right (default), Bottom, Left.
    "data-side": SheetSide::Right.as_str(),
    Sheet::ContentClose {}
    Sheet::Header {
        Sheet::Title { "Edit Profile" }
        Sheet::Description { "Make changes to your profile here." }
    }
    Sheet::Footer {
        Sheet::Close { "Close" }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Sheet::Root` | `SheetProps` | `Sheet::Root` sub-component. |
| `Sheet::ContentClose` | `Inline props` | `Sheet::ContentClose` sub-component. |
| `Sheet::Header` | `Inline props` | `Sheet::Header` sub-component. |
| `Sheet::Footer` | `Inline props` | `Sheet::Footer` sub-component. |
| `Sheet::Title` | `Dialog::TitleProps` | `Sheet::Title` sub-component. |
| `Sheet::Description` | `Dialog::DescriptionProps` | `Sheet::Description` sub-component. |
| `Sheet::Close` | `Inline props` | `Sheet::Close` sub-component. |

## Props & API Reference

### `Sheet::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `default` | — |
| `is_modal` | `ReadSignal<bool>` | `true` | — |
| `open` | `ReadSignal<Option<bool>>` | `default` | — |
| `default_open` | `bool` | `default` | — |
| `on_open_change` | `Callback<bool>` | `default` | — |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `SheetSide` | `Top`, `Right`, `Bottom`, `Left` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-side` | Resolved popover/tooltip placement side (`top`, `right`, `bottom`, `left`). |

## Accessibility & Keyboard

- Uses native semantic HTML elements and forwards all `aria-*` attributes for screen-reader compatibility.

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
