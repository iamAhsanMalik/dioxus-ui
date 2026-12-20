# Blitz Native Compatibility Matrix

This document tracks `dioxus-ui` compatibility with **Dioxus Native (Blitz)** (`dioxus 0.8.0-alpha.4`, `blitz 0.3.0-beta.7/8`, `stylo 0.25`, `taffy 0.16`, `anyrender 0.16`).

## Build Requirements

`dioxus-ui` components use `#[css_module]` (`dioxus-css-module`) for scoped stylesheets. When targeting Blitz Native, build and run through the Dioxus CLI so CSS modules and theme assets are bundled properly:

```bash
dx serve --platform native --release
# or
dx bundle --platform native --release
```

Running plain `cargo run --features native` skips the Dioxus asset pipeline and leaves component stylesheets unbundled.

## Enforced Library Guarantees

Stylelint (`.stylelintrc.json`) enforces the following Blitz-safety rules across `components/**/*.css`:

- **Zero `color-mix()` / `light-dark()`** — replaced by precomputed semantic alpha tokens in `components/assets/dx-components-theme.css` (`--dx-primary-*`, `--dx-secondary-*`, `--dx-error-*`, `--dx-focus-ring`, `--dx-input-bg-dark*`).
- **Zero `backdrop-filter` / `-webkit-backdrop-filter`** — solid and alpha surface tokens only.
- **Zero `position: sticky`** — standard flex/grid layout regions.
- **Zero 3D CSS (`perspective`, `transform-style: preserve-3d`)** — 2D transforms (`translateY`, `scaleX`) only.
- **State-driven attributes over `:has()`** — Calendar range caps (`td[data-selection-start]`, `td[data-selection-end]`), DragAndDropList drop targets (`[data-drop-after]`, `[data-adjacent-drop]`), Sidebar wrapper layout (`[data-side]`, `[data-variant]`), Sidebar badge positioning (`~` sibling selectors), and focus wrappers (`:focus-within`) avoid `:has()`.

## Remaining Progressive-Enhancement `:has()` Selectors

Twelve `:has()` rules remain solely as non-critical spacing/alignment refinements where parent components accept opaque `children: Element` (keeping the public compound API ergonomic and non-breaking):

| Component | File | Purpose | Blitz Behavior |
|---|---|---|---|
| `Button` | `components/src/components/button/style.css` | Tightens horizontal padding when an icon `<svg>` is a direct child | Renders with standard button padding (fully functional) |
| `Card` | `components/src/components/card/style.css` | Switches `CardHeader` to 2-column grid when `CardAction` is present | Falls back to stacked header layout |
| `Item` | `components/src/components/item/style.css` | Top-aligns `ItemMedia` when `ItemDescription` is present | Centers media vertically |
| `Sidebar` | `components/src/components/sidebar/style.css` | Menu action spacing & icon-only rail collapse clipping | Standard spacing; functional on desktop/native |

## Runtime Behavior on Blitz Native

| Capability | Web (WASM) | Desktop / Mobile WebView | Blitz Native |
|---|---|---|---|
| `primitives/src/dom.rs` helpers | `web_sys` (zero JS eval) | Hardened `document::eval` (`desktop`/`mobile` features) | Pure-Rust no-op + native RSX/Dioxus fallbacks |
| `Chart` (`Auto` / `Canvas`) | SVG or HTML5 `<canvas>` 2D | SVG (auto-fallback) | SVG (auto-fallback) |
| Overlay outside-click dismiss | `dom::add_outside_dismiss_listener` + RSX backdrop | `dom` WebView fallback + RSX backdrop | Pure-Dioxus RSX dismiss backdrop |
| `DragAndDropList` | HTML5 DnD + Pointer Capture + Keyboard | HTML5 DnD + Pointer Capture + Keyboard | Pointer Capture (`set_pointer_capture`) + Keyboard |
| `VirtualList` viewport sizing | `dom::observe_scroll_container` + `onresize` | `dom` WebView fallback + `onresize` | Native `onresize` (`ResizeData::get_content_box_size`) |

## Known Upstream Blitz Engine Limitations

These are upstream `DioxusLabs/blitz` engine items that `dioxus-ui` tracks and will adopt as Blitz matures:

1. **Full-window repaint per frame** (`DioxusLabs/blitz#1309`, `#233`): High-refresh displays (120–144+ Hz) can drop frames on complex screens until partial damage tracking and GPU layer caching land in Blitz/Anyrender.
2. **CSS `::placeholder` & custom scrollbars** (`DioxusLabs/blitz#389`): Input placeholder styling and `scrollbar-width`/`scrollbar-color` are ignored by Blitz until Stylo/Blitz paint adds support.
3. **`grid-template-rows: 0fr -> 1fr` transitions**: Smooth CSS grid height interpolation in `Accordion`/`Collapsible` snaps instead of animating smoothly on Blitz.
4. **`onvisible` event**: `dioxus-native-dom` currently marks `convert_visible_data` as `unimplemented!()`; `dioxus-ui` uses `onresize` and explicit state rather than `onvisible`.
