<div align="center">

<h1>Dioxus Ui</h1>

<p><strong>89 styled compound components &amp; 78 accessible headless primitives for Dioxus 0.8</strong><br/>
Blitz-ready · Zero <code>document::eval</code> · Live Light/Dark &amp; Accent Theming · Web, Desktop &amp; Mobile</p>

<p>
  <a href="https://iamahsanmalik.github.io/dioxus-ui/"><img src="https://img.shields.io/badge/Live_Docs-Explore_Now-5e6ad2?style=for-the-badge" alt="Live Docs"/></a>
  <a href="https://iamahsanmalik.github.io/dioxus-ui/catalog"><img src="https://img.shields.io/badge/Catalog-89_Components-10b981?style=for-the-badge" alt="89 Components"/></a>
  <a href="https://iamahsanmalik.github.io/dioxus-ui/demos"><img src="https://img.shields.io/badge/Interactive-Demo_Apps-f43f5e?style=for-the-badge" alt="Demo Apps"/></a>
</p>

<p>
  <img src="https://img.shields.io/badge/Dioxus-0.8.0--alpha.4-e96020?style=flat-square&logo=rust" alt="Dioxus 0.8"/>
  <img src="https://img.shields.io/badge/Blitz-100%25_Compatible-059669?style=flat-square" alt="Blitz Ready"/>
  <img src="https://img.shields.io/badge/document%3A%3Aeval-0-18181b?style=flat-square" alt="Zero eval"/>
  <img src="https://img.shields.io/badge/WCAG-2.2_AA-0ea5e9?style=flat-square" alt="WCAG 2.2 AA"/>
  <img src="https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-4f46e5?style=flat-square" alt="License"/>
</p>

<p>
  <a href="https://iamahsanmalik.github.io/dioxus-ui/">Live Playground</a> ·
  <a href="https://iamahsanmalik.github.io/dioxus-ui/catalog">Component Catalog</a> ·
  <a href="https://iamahsanmalik.github.io/dioxus-ui/demos">Demo Apps</a> ·
  <a href="https://iamahsanmalik.github.io/dioxus-ui/llms.txt">llms.txt</a> ·
  <a href="https://iamahsanmalik.github.io/dioxus-ui/skill">SKILL.md</a>
</p>

<br/>

<a href="https://iamahsanmalik.github.io/dioxus-ui/">
  <img src="assets/readme/showcase-preview.svg" alt="Dioxus Ui — 89 styled compound components, DataGrid, WorldMap, Charts, and dx-docs-kit showcase" width="100%"/>
</a>

</div>

---

## Interactive Flagship Components

Click any component below to test it live in the browser with **Light/Dark mode** and **Neutral / Ocean / Emerald / Rose** accent switching:

| Component | Category | Highlights | Live Interactive Demo |
| :--- | :--- | :--- | :--- |
| **`WorldMap`** | Logistics & Geo | 177 real Natural Earth countries, Flat & 3D Globe, SVG + HTML5 Canvas, zoom country labels, Haversine freight distance | [Try WorldMap →](https://iamahsanmalik.github.io/dioxus-ui/component/?name=world_map) |
| **`DataGrid`** | Enterprise Data | Multi-column sort, search, pagination, row selection, inline editing, totals, virtualization, remote query & CSV export | [Try DataGrid →](https://iamahsanmalik.github.io/dioxus-ui/component/?name=data_grid) |
| **`Chart`** | Data Viz | Area, Line, Bar, Stacked Bar, Donut/Pie, OHLC Candlestick & Sparklines with SVG + high-speed HTML5 Canvas | [Try Chart →](https://iamahsanmalik.github.io/dioxus-ui/component/?name=chart) |
| **`Form`** | Forms & Input | Schema validation, Auth, Settings & Multi-Step wizard flows with accessible `Form::Message` alerts | [Try Form →](https://iamahsanmalik.github.io/dioxus-ui/component/?name=form) |
| **`Command`** | Navigation | Keyboard-first `⌘K` command palette with fuzzy search, groups & shortcuts | [Try Command →](https://iamahsanmalik.github.io/dioxus-ui/component/?name=command) |
| **`Dialog` & `Sheet`** | Overlays | Focus-trapped modals, drawers, and side sheets with Blitz-safe dismiss backdrops | [Try Dialog →](https://iamahsanmalik.github.io/dioxus-ui/component/?name=dialog) |
| **`DatePicker`** | Forms & Input | Accessible calendar popover, range selection & keyboard navigation | [Try DatePicker →](https://iamahsanmalik.github.io/dioxus-ui/component/?name=date_picker) |
| **`Stepper`** | Navigation | Multi-step progress indicators with completed states, descriptions & keyboard support | [Try Stepper →](https://iamahsanmalik.github.io/dioxus-ui/component/?name=stepper) |
| **`Sidebar` & `Dock`** | Workspace | Collapsible app shell sidebars and multi-pane IDE dock layouts | [Try Sidebar →](https://iamahsanmalik.github.io/dioxus-ui/component/?name=sidebar) |
| **`AI Bubble` & `MessageScroller`** | AI & Chat | Auto-scrolling chat viewports, unread pills, attachments & streaming message bubbles | [Try AI Chat →](https://iamahsanmalik.github.io/dioxus-ui/component/?name=message_scroller) |

> Browse all **89 components** visually in the [4-Column Component Catalog](https://iamahsanmalik.github.io/dioxus-ui/catalog) or launch full apps in [Demo Apps](https://iamahsanmalik.github.io/dioxus-ui/demos).

---

## Why Dioxus Ui?

- **Ergonomic Compound API** — Clean namespaced components (`Dialog::Root`, `DataGrid::Root`, `Chart::Root`, `WorldMap::Root`, `Form::Root`, `Stepper::Root`, `Tabs::Root`) inspired by Base UI & shadcn/ui.
- **100% Blitz & Cross-Target Safe** — Zero `document::eval`, zero unsupported CSS (`backdrop-filter`, `color-mix`, `light-dark`, `position: sticky` in component stylesheets), and automatic SVG fallbacks whenever HTML5 Canvas is unavailable on Blitz, Desktop, or SSR.
- **Live Theme & Accent Tokens** — Switch between Light/Dark mode and `neutral`, `ocean`, `emerald`, and `rose` accents via `data-theme` and `data-accent` attributes (`--dx-accent`, `--dx-accent-fg`, `--dx-focus-ring`).
- **AI & Coding-Agent Native** — Powered by [`dx-docs-kit`](https://iamahsanmalik.github.io/docs-kit/) with [`llms.txt`](https://iamahsanmalik.github.io/dioxus-ui/llms.txt), [`llms-full.txt`](https://iamahsanmalik.github.io/dioxus-ui/llms-full.txt), and [`SKILL.md`](https://iamahsanmalik.github.io/dioxus-ui/skill) plus one-click Markdown doc copy on every component page.

---

## Quick Start

### 1. Install via CLI or `Cargo.toml`

```bash
dx components add button dialog data_grid chart world_map
```

```toml
[dependencies]
dioxus = "0.8.0-alpha.4"
dioxus-primitives = { git = "https://github.com/iamAhsanMalik/dioxus-ui" }
dioxus-components = { git = "https://github.com/iamAhsanMalik/dioxus-ui" }
```

### 2. Interactive Code Examples

<details open>
<summary><strong>Compound Dialog + Theme Stylesheet</strong></summary>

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
                Dialog::Description {
                    "Accessible, theme-aware components for Web, Desktop, and Blitz."
                }
            }
        }
    }
}
```

</details>

<details>
<summary><strong>WorldMap — Shipment Route & Geodesic Distance Calculator</strong></summary>

```rust
use dioxus::prelude::*;
use dioxus_components::world_map::{
    distance_km, port_presets, MapRoute, RouteMode, WorldMapProjection, WorldMapRenderer,
};
use dioxus_components::WorldMap;

#[component]
fn ShipmentMap() -> Element {
    let hubs = port_presets();
    let route = MapRoute::new("lane-1", "KL -> Rotterdam", hubs[0].clone(), hubs[4].clone())
        .with_mode(RouteMode::Sea);
    let km = distance_km(&route.origin, &route.destination);

    rsx! {
        WorldMap::Root {
            projection: WorldMapProjection::Globe,
            renderer: WorldMapRenderer::Auto,
            routes: vec![route],
            WorldMap::Header {
                WorldMap::Title { "Port Klang -> Rotterdam ({km:.0} km)" }
            }
            WorldMap::Canvas { aria_label: "Global freight route map" }
            WorldMap::Tooltip {}
        }
    }
}
```

</details>

<details>
<summary><strong>DataGrid — Sort, Filter, Inline Edit & CSV Export</strong></summary>

```rust
use std::rc::Rc;
use dioxus::prelude::*;
use dioxus_components::data_grid::GridColumn;
use dioxus_components::DataGrid;

#[derive(Clone, PartialEq)]
struct Row { id: u32, name: String, role: String }

#[component]
fn TeamGrid(rows: Rc<[Row]>) -> Element {
    let columns = vec![
        GridColumn::new("name", "Name", |r: &Row| rsx! { "{r.name}" }).sortable(|r| r.name.clone()),
        GridColumn::new("role", "Role", |r: &Row| rsx! { "{r.role}" }).sortable(|r| r.role.clone()),
    ];

    rsx! {
        DataGrid::Root::<Row> {
            rows,
            columns,
            row_id: |r: &Row| r.id.to_string(),
            page_size: 10,
            selectable: true,
            export_csv_filename: Some("team.csv"),
        }
    }
}
```

</details>

---

## Adoreka Dioxus Ecosystem

| Project | Role | Live Site |
| :--- | :--- | :--- |
| **`dioxus-ui`** | 89 styled compound components & 78 headless WAI-ARIA primitives | [iamahsanmalik.github.io/dioxus-ui](https://iamahsanmalik.github.io/dioxus-ui/) |
| **`adoreka-charts`** | 15 headless `ChartKind`s, 5M-point LTTB Canvas2D & 177-country 3D WorldMap | [iamahsanmalik.github.io/adoreka-charts](https://iamahsanmalik.github.io/adoreka-charts/) |
| **`dx-docs-kit`** | Zero-eval Linear/Geist documentation & landing shell for Dioxus 0.8 | [iamahsanmalik.github.io/docs-kit](https://iamahsanmalik.github.io/docs-kit/) |

---

## Workspace Architecture

| Crate / Folder | Role |
| :--- | :--- |
| `primitives/` | 78 unstyled, keyboard-accessible headless primitives (`dioxus-primitives`) |
| `components/` | 89 styled compound components + Light/Dark & accent theme tokens (`dioxus-components`) |
| `preview/` | Interactive `dx-docs-kit` docs site, 4-column visual catalog, live theme switcher & demo apps |
| `playwright/` | Cross-browser E2E & WCAG 2.2 AA accessibility suite (Chromium, Firefox, WebKit) |

## Local Development & CI Checks

```bash
# Launch the interactive docs & playground
cd preview && dx serve

# Formatting, Clippy (host + wasm32), and unit tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --target wasm32-unknown-unknown -p dioxus-primitives -p dioxus-components -- -D warnings
cargo test -p dioxus-primitives -p dioxus-components

# Blitz-safe CSS & idiomatic property-order check
npx stylelint "preview/**/*.css" "components/**/*.css" --max-warnings=0
```

## Credits & License

Originally forked from and inspired by [DioxusLabs/components](https://github.com/DioxusLabs/components) and [Base UI](https://base-ui.com/).  
Dual-licensed under [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE).
