High-speed headless charting component supporting **Line**, **Bar**, **StackedBar**, **Area**, **Pie/Donut**, **Scatter**, **Sparkline**, and **Candlestick** visualizations.

- **Hybrid rendering**: `ChartRenderer::Svg` (default, full SSR + DOM/ARIA), `ChartRenderer::Canvas` (HiDPI HTML5 `<canvas>` via typed `web_sys`, zero `document::eval`), and `ChartRenderer::Auto` (switches automatically above `canvas_threshold`).
- **Large dataset support**: Optional `max_points` enables pure-Rust LTTB downsampling preserving visual peaks and valleys.
- **Interactive polish**: Smooth cubic Bezier curves (`smooth: true`), nice axis ticks, hover crosshair guide, and clickable legend series toggling.

> Built on the headless `dioxus_primitives::Chart` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add chart`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::Chart;
use dioxus_components::chart::{ChartKind, ChartRenderer};
```

## Component Structure

```rust
rsx! {
    Chart::Root {
        Chart::Header { /* ... */ }
        Chart::Title { /* ... */ }
        Chart::Canvas { /* ... */ }
        Chart::Legend { /* ... */ }
    }
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Chart::Root` | `ChartPrimitive::RootProps` | `Chart::Root` sub-component. |
| `Chart::Header` | `ChartPrimitive::HeaderProps` | `Chart::Header` sub-component. |
| `Chart::Title` | `ChartPrimitive::TitleProps` | `Chart::Title` sub-component. |
| `Chart::Canvas` | `ChartPrimitive::CanvasProps` | `Chart::Canvas` sub-component. |
| `Chart::Legend` | `ChartPrimitive::LegendProps` | `Chart::Legend` sub-component. |
| `Chart::Tooltip` | `ChartPrimitive::TooltipProps` | `Chart::Tooltip` sub-component. |

## Props & API Reference

### `Chart::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `kind` | `ReadSignal<ChartKind>` | `default` | Visualization type (`Line`, `Bar`, `StackedBar`, `Area`, `Pie`, `Scatter`, `Sparkline`, `Candlestick`). |
| `renderer` | `ReadSignal<ChartRenderer>` | `default` | Rendering backend (`Svg`, `Canvas`, or `Auto`). |
| `canvas_threshold` | `usize` | `1_500` | Point threshold above which `ChartRenderer::Auto` switches to `<canvas>`. |
| `max_points` | `Option<usize>` | `default` | Optional LTTB downsampling cap per series (`>= 3`). |
| `smooth` | `bool` | `false` | Use smooth cubic Bezier curves for `Line`, `Area`, and `Sparkline`. |
| `show_grid` | `bool` | `true` | Show horizontal gridlines on Cartesian charts. |
| `show_axes` | `bool` | `true` | Show Y and X axis tick labels on Cartesian charts. |
| `inner_radius` | `f64` | `0.0` | Donut inner radius ratio (`0.0..=0.85`) for `ChartKind::Pie`. |
| `series` | `ReadSignal<Vec<ChartSeries>>` | `default` | Data series for Line, Bar, StackedBar, Area, Pie, Scatter, and Sparkline charts. |
| `candles` | `ReadSignal<Vec<CandlePoint>>` | `default` | OHLC candle points for `ChartKind::Candlestick`. |
| `width` | `f64` | `600.0` | Chart viewport width in logical pixels. Defaults to `600.0`. |
| `height` | `f64` | `260.0` | Chart viewport height in logical pixels. Defaults to `260.0`. |
| `aria_label` | `String` | `"Data chart"` | Accessible label for the chart figure. |

### `Chart::Canvas`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `aria_label` | `String` | `"Chart plot"` | Accessible label for the `<svg>` or `<canvas>` graphic. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `ChartKind` | `Line`, `Bar`, `StackedBar`, `Area`, `Pie`, `Scatter`, `Sparkline`, `Candlestick` |
| `ChartRenderer` | `Svg`, `Canvas`, `Auto` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-active` | Present on the active navigation link, step, or item. |
| `data-bullish` | State or structural hook `data-bullish` applied by the primitive. |
| `data-chart-bar` | State or structural hook `data-chart-bar` applied by the primitive. |
| `data-chart-candle` | State or structural hook `data-chart-candle` applied by the primitive. |
| `data-chart-canvas` | State or structural hook `data-chart-canvas` applied by the primitive. |
| `data-chart-crosshair` | State or structural hook `data-chart-crosshair` applied by the primitive. |
| `data-chart-donut-label` | State or structural hook `data-chart-donut-label` applied by the primitive. |
| `data-chart-donut-value` | State or structural hook `data-chart-donut-value` applied by the primitive. |
| `data-chart-header` | State or structural hook `data-chart-header` applied by the primitive. |
| `data-chart-legend` | State or structural hook `data-chart-legend` applied by the primitive. |
| `data-chart-legend-item` | State or structural hook `data-chart-legend-item` applied by the primitive. |
| `data-chart-point` | State or structural hook `data-chart-point` applied by the primitive. |
| `data-chart-root` | State or structural hook `data-chart-root` applied by the primitive. |
| `data-chart-series` | State or structural hook `data-chart-series` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="img"`, `role="list"`, `role="listitem"`, `role="status"`
- **ARIA Attributes:** `aria-hidden`, `aria-label`, `aria-live`, `aria-pressed`

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::Chart`.
