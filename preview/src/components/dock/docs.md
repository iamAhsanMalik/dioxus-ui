# Dock

IDE-style dockable workspace with split panes, tabbed groups, zoom toggle, and persisted layout.

> Built on the headless `dioxus_primitives::Dock` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add dock`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::dock::{Dock, DockSplit, DockPane, DockHeader, DockTabList, DockTab, DockCloseButton, DockZoomButton, DockOrientation};
```

## Component Structure

```rust
rsx! {
    Dock {
        DockSplit { /* ... */ }
        DockPane { /* ... */ }
        DockHeader { /* ... */ }
        DockTabList { /* ... */ }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Dock` | `DockPrimitive::RootProps` | `Dock` sub-component. |
| `DockSplit` | `DockPrimitive::SplitProps` | `DockSplit` sub-component. |
| `DockPane` | `DockPrimitive::PaneProps` | `DockPane` sub-component. |
| `DockHeader` | `DockPrimitive::HeaderProps` | `DockHeader` sub-component. |
| `DockTabList` | `DockPrimitive::TabListProps` | `DockTabList` sub-component. |
| `DockTab` | `DockPrimitive::TabProps` | `DockTab` sub-component. |
| `DockCloseButton` | `DockPrimitive::CloseButtonProps` | `DockCloseButton` sub-component. |
| `DockZoomButton` | `DockPrimitive::ZoomButtonProps` | `DockZoomButton` sub-component. |
| `DockPanel` | `DockPrimitive::PanelProps` | `DockPanel` sub-component. |

## Props & API Reference

### `Dock`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `default_layout` | `DockLayoutState` | `default` | Initial workspace layout state. |
| `storage_key` | `Option<String>` | `default` | Optional `localStorage` key for automatic layout persistence on web targets. |
| `on_layout_change` | `Option<Callback<DockLayoutState>>` | `default` | Callback invoked whenever active tabs, closed tabs, zoom, or split ratios change. |
| `aria_label` | `String` | `"Workspace dock"` | Accessible region label. |

### `DockSplit`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `String` | `required` | Unique split identifier. |
| `orientation` | `DockOrientation` | `default` | Split axis orientation. |
| `default_ratio` | `f64` | `0.5` | Default primary pane ratio (`0.1..=0.9`). |

### `DockPane`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `String` | `required` | Unique pane identifier. |
| `default_tab` | `String` | `default` | Default active tab id within this pane. |

### `DockTabList`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Pane tabs"` | Accessible label for the tab strip. |

### `DockTab`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `id` | `String` | `required` | Unique tab identifier. |

### `DockCloseButton`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `tab_id` | `String` | `required` | Tab id to close. |
| `aria_label` | `String` | `"Close tab"` | Accessible label for the close button. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `DockOrientation` | `Horizontal`, `Vertical` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-dock` | State or structural hook `data-dock` applied by the primitive. |
| `data-dock-close` | State or structural hook `data-dock-close` applied by the primitive. |
| `data-dock-header` | State or structural hook `data-dock-header` applied by the primitive. |
| `data-dock-pane` | State or structural hook `data-dock-pane` applied by the primitive. |
| `data-dock-panel` | State or structural hook `data-dock-panel` applied by the primitive. |
| `data-dock-split` | State or structural hook `data-dock-split` applied by the primitive. |
| `data-dock-tab` | State or structural hook `data-dock-tab` applied by the primitive. |
| `data-dock-tab-list` | State or structural hook `data-dock-tab-list` applied by the primitive. |
| `data-dock-zoom` | State or structural hook `data-dock-zoom` applied by the primitive. |
| `data-orientation` | Layout orientation (`horizontal` or `vertical`). |
| `data-ratio` | State or structural hook `data-ratio` applied by the primitive. |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |
| `data-zoomed` | State or structural hook `data-zoomed` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="region"`, `role="tab"`, `role="tablist"`, `role="tabpanel"`
- **ARIA Attributes:** `aria-label`, `aria-pressed`, `aria-selected`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Dock`.
