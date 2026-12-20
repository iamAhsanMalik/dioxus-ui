The Sidebar component is a vertical interface panel fixed to the screen edge, displaying navigation menus or filters that enable quick access to different sections of an application.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add sidebar`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Sidebar;
use dioxus_components::sidebar::{SidebarState, SidebarSide, SidebarVariant};
```

## Component Structure

```rust
// Provider: supplies open/side/collapsible signals and ⌘/Ctrl+B toggle
Sidebar::Provider {
    Sidebar::Root {
        side: SidebarSide::Left,                     // left/right placement
        variant: SidebarVariant::Sidebar,            // chrome: Sidebar | Floating | Inset
        collapsible: SidebarCollapsible::Offcanvas,  // behavior: Offcanvas | Icon | None

        // Layout - Header
        Sidebar::Header {
            Sidebar::Trigger {}                        // toggle button (as)
        }

        // Layout - Scrollable content area
        Sidebar::Content {
            Sidebar::Group {
                Sidebar::GroupLabel { "..." }          // optional label (as)
                Sidebar::GroupAction { "..." }         // optional action (as)
                Sidebar::GroupContent {                // wraps menus
                    Sidebar::Menu {
                        Sidebar::MenuItem {
                            Sidebar::MenuButton {      // primary item (as)
                                is_active: true,     // highlight state
                                tooltip: rsx!("..."),// Option<Element>; wraps tooltip only when Some
                                Icon {}              // icon node
                                span { "..." }       // text node
                            }
                            Sidebar::MenuAction { show_on_hover: true, Icon {} } // trailing action (as)
                            Sidebar::MenuBadge { "+..." }                        // optional badge
                        }
                        Sidebar::MenuItem {            // nested submenu
                            Sidebar::MenuSub {
                                Sidebar::MenuSubItem {
                                    Sidebar::MenuSubButton { "..." } // submenu button/link (as)
                                }
                            }
                        }
                    }
                }
            }
        }

        // Layout -  Footer
        Sidebar::Footer {
            Sidebar::Menu { /* ... */ }
        }
    }

    // Optional desktop rail controller placed between rail and content
    Sidebar::Rail {}                               // draggable resize handle

    // Layout - Main content area beside the rail
    Sidebar::Inset { /* ... */ }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Sidebar::Provider` | `Inline props` | `Sidebar::Provider` sub-component. |
| `Sidebar::Root` | `Inline props` | `Sidebar::Root` sub-component. |
| `Sidebar::Trigger` | `Inline props` | `Sidebar::Trigger` sub-component. |
| `Sidebar::Rail` | `Inline props` | `Sidebar::Rail` sub-component. |
| `Sidebar::Inset` | `Inline props` | `Sidebar::Inset` sub-component. |
| `Sidebar::Header` | `Inline props` | `Sidebar::Header` sub-component. |
| `Sidebar::Content` | `Inline props` | `Sidebar::Content` sub-component. |
| `Sidebar::Footer` | `Inline props` | `Sidebar::Footer` sub-component. |
| `Sidebar::Separator` | `Inline props` | `Sidebar::Separator` sub-component. |
| `Sidebar::Group` | `Inline props` | `Sidebar::Group` sub-component. |
| `Sidebar::GroupLabel` | `Inline props` | `Sidebar::GroupLabel` sub-component. |
| `Sidebar::GroupAction` | `Inline props` | `Sidebar::GroupAction` sub-component. |
| `Sidebar::GroupContent` | `Inline props` | `Sidebar::GroupContent` sub-component. |
| `Sidebar::Menu` | `Inline props` | `Sidebar::Menu` sub-component. |
| `Sidebar::MenuItem` | `Inline props` | `Sidebar::MenuItem` sub-component. |
| `Sidebar::MenuButton` | `Inline props` | `Sidebar::MenuButton` sub-component. |
| `Sidebar::MenuAction` | `Inline props` | `Sidebar::MenuAction` sub-component. |
| `Sidebar::MenuBadge` | `Inline props` | `Sidebar::MenuBadge` sub-component. |
| `Sidebar::MenuSkeleton` | `Inline props` | `Sidebar::MenuSkeleton` sub-component. |
| `Sidebar::MenuSub` | `Inline props` | `Sidebar::MenuSub` sub-component. |
| `Sidebar::MenuSubItem` | `Inline props` | `Sidebar::MenuSubItem` sub-component. |
| `Sidebar::MenuSubButton` | `Inline props` | `Sidebar::MenuSubButton` sub-component. |

## Props & API Reference

### `Sidebar::GroupLabel`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `r#as` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | — |

### `Sidebar::GroupAction`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `r#as` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | — |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `SidebarState` | `Expanded`, `Collapsed` |
| `SidebarSide` | `Left`, `Right` |
| `SidebarVariant` | `Sidebar`, `Floating`, `Inset` |
| `SidebarCollapsible` | `Offcanvas`, `Icon`, `None` |
| `SidebarMenuButtonVariant` | `Default`, `Outline` |
| `SidebarMenuButtonSize` | `Default`, `Sm`, `Lg` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-active` | Present on the active navigation link, step, or item. |
| `data-collapsible` | State or structural hook `data-collapsible` applied by the primitive. |
| `data-mobile` | State or structural hook `data-mobile` applied by the primitive. |
| `data-show-on-hover` | State or structural hook `data-show-on-hover` applied by the primitive. |
| `data-side` | Resolved popover/tooltip placement side (`top`, `right`, `bottom`, `left`). |
| `data-sidebar` | State or structural hook `data-sidebar` applied by the primitive. |
| `data-size` | Size scale hook (`sm`, `md`, `lg`). |
| `data-state` | Current visual/lifecycle state (e.g. `open`/`closed`, `checked`/`unchecked`, `active`/`inactive`). |
| `data-variant` | Semantic visual variant (`default`, `primary`, `secondary`, `destructive`, `outline`, etc.). |

## Accessibility & Keyboard

- **ARIA Roles:** Semantic native HTML roles
- **ARIA Attributes:** `aria-label`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
