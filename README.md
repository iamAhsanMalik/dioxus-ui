# Dioxus Ui

A modern, accessible, **Blitz-ready** UI component library for [Dioxus 0.8](https://dioxuslabs.com/) — featuring **82 styled components**, **76 headless primitives**, a clean **Compound Component API**, **zero `document::eval`**, and built-in **Light/Dark + Accent theming** across Web, Desktop, Mobile, and Blitz.

[Live Docs & Interactive Showcase](https://iamahsanmalik.github.io/dioxus-ui/) · [Component Catalog](https://iamahsanmalik.github.io/dioxus-ui/catalog) · [llms.txt](https://iamahsanmalik.github.io/dioxus-ui/llms.txt) · [SKILL.md](https://iamahsanmalik.github.io/dioxus-ui/SKILL.md)

---

## Highlights

- **82 Styled Components & 76 Headless Primitives**: Forms, Navigation, Overlays, Feedback, Disclosure, and Data Display — including flagship **DataGrid**, **Chart** (SVG + HTML5 Canvas), **WorldMap** (Flat & 3D Globe, SVG + Canvas, geodesic freight math), **Form** validation, **Command Palette**, **Date/Time Pickers**, **Sidebar**, and **AI Chat Bubbles**.
- **Compound Component API**: Every multi-part component is ergonomically namespaced (`Dialog::Root`, `DataGrid::Root`, `Chart::Root`, `WorldMap::Root`, `Form::Root`, `Stepper::Root`, `Tabs::Root`, etc.) with clean Rust ergonomics and full ARIA/keyboard support.
- **100% Blitz & Cross-Target Safe**: Zero `document::eval`, zero unsupported CSS (`backdrop-filter`, `color-mix`, `light-dark`, `position: sticky` in component stylesheets), and automatic SVG fallbacks whenever HTML5 Canvas is unavailable on Blitz, Desktop, or SSR.
- **Live Theme & Accent System**: Built-in Light/Dark mode plus `neutral`, `ocean`, `emerald`, and `rose` accent presets powered by semantic CSS tokens (`--dx-accent`, `--dx-accent-fg`, `--dx-focus-ring`, `--primary-color-*`, `--secondary-color-*`).
- **AI & Coding-Agent Ready**: Ships with [`llms.txt`](https://iamahsanmalik.github.io/dioxus-ui/llms.txt), [`llms-full.txt`](https://iamahsanmalik.github.io/dioxus-ui/llms-full.txt), and [`SKILL.md`](https://iamahsanmalik.github.io/dioxus-ui/SKILL.md) plus one-click Markdown doc copy on every component page.

---

## Quick Start

### Install via Dioxus CLI

```bash
dx components add button dialog data_grid chart world_map
```

### Or add directly in `Cargo.toml`

```toml
[dependencies]
dioxus = "0.8.0-alpha.4"
dioxus-primitives = { git = "https://github.com/iamAhsanMalik/dioxus-ui" }
dioxus-components = { git = "https://github.com/iamAhsanMalik/dioxus-ui" }
```

Include the theme stylesheet once at your app root:

```rust
use dioxus::prelude::*;
use dioxus_components::{Button, Dialog};

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: dioxus_components::THEME }
        Dialog::Root {
            Dialog::Trigger { Button { "Open Dialog" } }
            Dialog::Content {
                Dialog::Title { "Welcome to Dioxus Ui" }
                Dialog::Description { "Accessible, theme-aware components for Web, Desktop, and Blitz." }
            }
        }
    }
}
```

---

## Workspace Layout

| Crate / Folder | Purpose |
| --- | --- |
| `primitives/` | 76 unstyled, accessible headless primitives (`dioxus-primitives`) |
| `components/` | 82 styled compound components + theme tokens (`dioxus-components`) |
| `preview/` | Interactive documentation site, 4-column catalog, live playground & demos |
| `playwright/` | Cross-browser E2E & WCAG 2.2 AA accessibility test suite (Chromium, Firefox, WebKit) |

---

## Local Development & Verification

```bash
# Run the interactive docs & preview app
cd preview && dx serve

# Type-check, lint, format, and unit tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p dioxus-primitives -p dioxus-components

# Stylelint (Blitz-safe CSS & idiomatic property order)
npx stylelint "preview/**/*.css" "components/**/*.css" --max-warnings=0
```

---

## License

Dual-licensed under [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE).
