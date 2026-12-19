Drawers slide in from any screen edge with backdrop dismissal, Escape-to-close, and modal focus trapping.

> Built on the headless `dioxus_primitives::Drawer` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add drawer`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::drawer::{Drawer, DrawerTrigger, DrawerBackdrop, DrawerContent, DrawerHandle, DrawerTitle, DrawerDescription, DrawerClose, DrawerSide};
```

## Component Structure

```rust
Drawer {
    DrawerTrigger { "Open Drawer" }
    DrawerBackdrop {}
    DrawerContent {
        DrawerHandle {}
        DrawerTitle { "Filters" }
        DrawerDescription { "Adjust view settings." }
        DrawerClose { "Close" }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Drawer` | `DrawerPrimitive::RootProps` | `Drawer` sub-component. |
| `DrawerTrigger` | `DrawerPrimitive::TriggerProps` | `DrawerTrigger` sub-component. |
| `DrawerBackdrop` | `DrawerPrimitive::BackdropProps` | `DrawerBackdrop` sub-component. |
| `DrawerContent` | `DrawerPrimitive::PopupProps` | `DrawerContent` sub-component. |
| `DrawerHandle` | `DrawerPrimitive::HandleProps` | `DrawerHandle` sub-component. |
| `DrawerTitle` | `DrawerPrimitive::TitleProps` | `DrawerTitle` sub-component. |
| `DrawerDescription` | `DrawerPrimitive::DescriptionProps` | `DrawerDescription` sub-component. |
| `DrawerClose` | `DrawerPrimitive::CloseProps` | `DrawerClose` sub-component. |

## Props & API Reference

### `Drawer`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `ReadSignal<Option<String>>` | `default` | Optional explicit DOM id for the drawer popup. |
| `open` | `ReadSignal<Option<bool>>` | `default` | Controlled open state. |
| `default_open` | `bool` | `default` | Initial open state when uncontrolled. |
| `on_open_change` | `Callback<bool>` | `default` | Callback invoked when the drawer requests an open state change. |
| `side` | `ReadSignal<DrawerSide>` | `default` | Edge of the viewport from which the drawer enters. |
| `modal` | `ReadSignal<bool>` | `true` | Whether the drawer traps focus and behaves as a modal dialog. |

### `DrawerBackdrop`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `close_on_click` | `bool` | `true` | Whether clicking the backdrop dismisses the drawer. Defaults to `true`. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `DrawerSide` | `Bottom`, `Right`, `Left`, `Top` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-closed` | Present while the overlay or popup is closed or exiting. |
| `data-drawer-handle` | State or structural hook `data-drawer-handle` applied by the primitive. |
| `data-open` | Present when the disclosure, overlay, or popup is open. |
| `data-side` | Resolved popover/tooltip placement side (`top`, `right`, `bottom`, `left`). |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |

## Accessibility & Keyboard

- **ARIA Roles:** `role="dialog"`
- **ARIA Attributes:** `aria-controls`, `aria-describedby`, `aria-expanded`, `aria-haspopup`, `aria-hidden`, `aria-labelledby`, `aria-modal`

## Usage Patterns

- **Controlled & Uncontrolled State:** Pass a `default_*` prop for self-managed state, or bind a `Signal` together with its `on_*_change` handler to control state from a parent component.
- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Drawer`.
