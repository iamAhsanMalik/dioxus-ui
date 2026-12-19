The Sidebar component is a vertical interface panel fixed to the screen edge, displaying navigation menus or filters that enable quick access to different sections of an application.

> Pure Rust Dioxus 0.8 component with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add sidebar`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::sidebar::{SidebarProvider, Sidebar, SidebarTrigger, SidebarRail, SidebarInset, SidebarHeader, SidebarContent, SidebarFooter, SidebarState, SidebarSide, SidebarVariant};
```

## Component Structure

```rust
// Provider: supplies open/side/collapsible signals and ⌘/Ctrl+B toggle
SidebarProvider {
    Sidebar {
        side: SidebarSide::Left,                     // left/right placement
        variant: SidebarVariant::Sidebar,            // chrome: Sidebar | Floating | Inset
        collapsible: SidebarCollapsible::Offcanvas,  // behavior: Offcanvas | Icon | None

        // Layout - Header
        SidebarHeader {
            SidebarTrigger {}                        // toggle button (as)
        }

        // Layout - Scrollable content area
        SidebarContent {
            SidebarGroup {
                SidebarGroupLabel { "..." }          // optional label (as)
                SidebarGroupAction { "..." }         // optional action (as)
                SidebarGroupContent {                // wraps menus
                    SidebarMenu {
                        SidebarMenuItem {
                            SidebarMenuButton {      // primary item (as)
                                is_active: true,     // highlight state
                                tooltip: rsx!("..."),// Option<Element>; wraps tooltip only when Some
                                Icon {}              // icon node
                                span { "..." }       // text node
                            }
                            SidebarMenuAction { show_on_hover: true, Icon {} } // trailing action (as)
                            SidebarMenuBadge { "+..." }                        // optional badge
                        }
                        SidebarMenuItem {            // nested submenu
                            SidebarMenuSub {
                                SidebarMenuSubItem {
                                    SidebarMenuSubButton { "..." } // submenu button/link (as)
                                }
                            }
                        }
                    }
                }
            }
        }

        // Layout -  Footer
        SidebarFooter {
            SidebarMenu { /* ... */ }
        }
    }

    // Optional desktop rail controller placed between rail and content
    SidebarRail {}                               // draggable resize handle

    // Layout - Main content area beside the rail
    SidebarInset { /* ... */ }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `SidebarProvider` | `Inline props` | `SidebarProvider` sub-component. |
| `Sidebar` | `Inline props` | `Sidebar` sub-component. |
| `SidebarTrigger` | `Inline props` | `SidebarTrigger` sub-component. |
| `SidebarRail` | `Inline props` | `SidebarRail` sub-component. |
| `SidebarInset` | `Inline props` | `SidebarInset` sub-component. |
| `SidebarHeader` | `Inline props` | `SidebarHeader` sub-component. |
| `SidebarContent` | `Inline props` | `SidebarContent` sub-component. |
| `SidebarFooter` | `Inline props` | `SidebarFooter` sub-component. |
| `SidebarSeparator` | `Inline props` | `SidebarSeparator` sub-component. |
| `SidebarGroup` | `Inline props` | `SidebarGroup` sub-component. |
| `SidebarGroupLabel` | `Inline props` | `SidebarGroupLabel` sub-component. |
| `SidebarGroupAction` | `Inline props` | `SidebarGroupAction` sub-component. |
| `SidebarGroupContent` | `Inline props` | `SidebarGroupContent` sub-component. |
| `SidebarMenu` | `Inline props` | `SidebarMenu` sub-component. |
| `SidebarMenuItem` | `Inline props` | `SidebarMenuItem` sub-component. |
| `SidebarMenuButton` | `Inline props` | `SidebarMenuButton` sub-component. |
| `SidebarMenuAction` | `Inline props` | `SidebarMenuAction` sub-component. |
| `SidebarMenuBadge` | `Inline props` | `SidebarMenuBadge` sub-component. |
| `SidebarMenuSkeleton` | `Inline props` | `SidebarMenuSkeleton` sub-component. |
| `SidebarMenuSub` | `Inline props` | `SidebarMenuSub` sub-component. |
| `SidebarMenuSubItem` | `Inline props` | `SidebarMenuSubItem` sub-component. |
| `SidebarMenuSubButton` | `Inline props` | `SidebarMenuSubButton` sub-component. |

## Props & API Reference

### `SidebarGroupLabel`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `r#as` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | — |

### `SidebarGroupAction`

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
