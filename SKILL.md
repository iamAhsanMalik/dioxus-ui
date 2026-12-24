---
name: dioxus-ui
description: Build accessible, keyboard-navigable Dioxus 0.8 user interfaces with Dioxus Ui (headless dioxus-primitives compound components, styled dioxus-components wrappers, and Tailwind v4 composition).
---

# Dioxus Ui Skill

Use this guide when building or refactoring UI in a Dioxus 0.8 application with **Dioxus Ui** (`https://github.com/iamAhsanMalik/dioxus-ui`).

## Architecture & Packages

- **`dioxus-primitives` (headless default):** 78 accessible, unstyled compound components with WAI-ARIA roles, roving tabindex, focus trapping, outside-click dismissal, and animated open/close lifecycles. Zero `document::eval` calls — uses typed `web-sys` bindings on WASM and zero-cost fallbacks on SSR/native.
- **`dioxus-components` (optional styled layer):** Styled wrappers using scoped CSS modules and CSS custom property design tokens (`--primary-color-*`, `--secondary-color-*`, `--focused-border-color`).

## Installation

Add `dioxus-primitives` (headless) and optionally `dioxus-components` (styled) to `Cargo.toml`:

```toml
[dependencies]
dioxus = "0.8"
dioxus-primitives = { git = "https://github.com/iamAhsanMalik/dioxus-ui", package = "dioxus-primitives" }
# Optional pre-styled wrappers:
dioxus-components = { git = "https://github.com/iamAhsanMalik/dioxus-ui", package = "dioxus-components" }
```

## Core Patterns (Dioxus 0.8)

### 1. Prefer Compound API Syntax
Headless primitives expose namespaced sub-components (`Root`, `Trigger`, `Panel`, `Popup`, `Item`, `Content`):

```rust
use dioxus::prelude::*;
use dioxus_primitives::Accordion;

#[component]
fn Faq() -> Element {
    rsx! {
        Accordion::Root { class: "w-full divide-y",
            Accordion::Item { index: 0,
                Accordion::Trigger { class: "flex w-full items-center justify-between py-4 text-left font-medium",
                    "Is Dioxus Ui accessible?"
                }
                Accordion::Panel { class: "pb-4 text-sm text-neutral-400",
                    "Yes. All interactive primitives implement WAI-ARIA patterns and keyboard navigation."
                }
            }
        }
    }
}
```

### 2. Styling with Data Attributes (Tailwind v4 or CSS)
Primitives expose predictable state attributes for CSS and Tailwind v4 arbitrary variants (`data-[state=open]:...`, `data-[open=true]:...`):

- `data-state="open" | "closed"` (overlays, popovers, dialogs, menus, drawers)
- `data-open="true" | "false"` (accordion, collapsible, disclosure)
- `data-disabled="true" | "false"`
- `data-highlighted="true" | "false"` (combobox, select, menu items)
- `data-side="top" | "right" | "bottom" | "left"` (drawer, sheet, popover, tooltip)

### 3. Controlled & Uncontrolled State
Most stateful primitives accept both `default_*` (uncontrolled) and controlled (`open` / `value` + `on_*_change: Callback<T>`) props:

```rust
let mut open = use_signal(|| false);

rsx! {
    Dialog::Root {
        open: open(),
        on_open_change: move |next| open.set(next),
        Dialog::Trigger { "Open" }
        Dialog::Backdrop { class: "fixed inset-0 bg-black/50" }
        Dialog::Popup { class: "fixed left-1/2 top-1/2 -translate-x-1/2 -translate-y-1/2 rounded-xl p-6",
            Dialog::Title { "Confirm action" }
            Dialog::Description { "This change can be undone later." }
        }
    }
}
```

### 4. Scoped vs Document Theme
`Theme::Provider` syncs `data-theme` on `<html>` by default. For local preview cards or embedded surfaces, pass `sync_document: false` so it only themes its own subtree.

### 5. Rules & Best Practices
- Never use `document::eval` inside reusable components; rely on Dioxus events and typed `web-sys` helpers.
- Always provide accessible labels (`aria_label`, `Dialog::Title`, `<label r#for=...>`) on interactive controls.
- Respect `prefers-reduced-motion: reduce` for transitions and keyframe animations.

## Component Catalog (89 Components)

- **Forms (23):** `button`, `input`, `textarea`, `label`, `checkbox`, `switch`, `radio_group`, `toggle`, `toggle_group`, `select`, `combobox`, `slider`, `calendar`, `date_picker`, `color_picker`, `field`, `fieldset`, `form`, `number_field`, `otp_input`, `rating`, `time_field`, `questionnaire`
- **Navigation (11):** `navbar`, `sidebar`, `tabs`, `pagination`, `menubar`, `toolbar`, `dropdown_menu`, `breadcrumb`, `command`, `stepper`, `dock`
- **Overlays (8):** `dialog`, `alert_dialog`, `sheet`, `popover`, `tooltip`, `hover_card`, `drawer`, `context_menu`
- **Feedback (7):** `toast`, `progress`, `skeleton`, `badge`, `alert`, `meter`, `spinner`
- **Disclosure (3):** `accordion`, `collapsible`, `tree_view`
- **Data Display (29):** `avatar`, `card`, `separator`, `aspect_ratio`, `item`, `list`, `drag_and_drop_list`, `virtual_list`, `scroll_area`, `tag_group`, `carousel`, `data_grid`, `grid_layout`, `description_list`, `image`, `kbd`, `resizable`, `status_bar`, `theme`, `attachment`, `bubble`, `marker`, `message`, `message_scroller`, `chart`, `diff`, `editor`, `settings`, `text_view`

## References

- Live Docs: https://iamahsanmalik.github.io/dioxus-ui/
- LLM Index: https://iamahsanmalik.github.io/dioxus-ui/llms.txt
- Full LLM Docs: https://iamahsanmalik.github.io/dioxus-ui/llms-full.txt
- Repository: https://github.com/iamAhsanMalik/dioxus-ui

## Media, Document & Geo Components

- `audio_player` (`dx components add audio_player`)
- `markdown` (`dx components add markdown`)
- `pdf_viewer` (`dx components add pdf_viewer`)
- `qr_code` (`dx components add qr_code`)
- `search_field` (`dx components add search_field`)
- `sound` (`dx components add sound`)
- `video_player` (`dx components add video_player`)
- `world_map` (`dx components add world_map`)
