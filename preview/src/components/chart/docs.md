Chart is a pure-Rust Dioxus data visualization suite supporting 8 chart types (`Line`, `Area`, `Bar`, `StackedBar`, `Pie` / Donut, `Scatter`, `Sparkline`, and `Candlestick`), dual SVG + HTML5 Canvas rendering (`ChartRenderer::Auto`), interactive series legend toggling, hover tooltips, and built-in LTTB downsampling.

> Built on the headless `dioxus_primitives::Chart` primitive with zero `document::eval` overhead. Works across Web (WASM), Desktop, and Blitz (via automatic SVG fallback).

## Import

Install via the CLI (`dx components add chart`) and import the compound namespace:

```rust
use dioxus::prelude::*;
use dioxus_components::Chart;
use dioxus_components::chart::{CandlePoint, ChartKind, ChartPoint, ChartRenderer, ChartSeries};
```

## Component Structure

```rust
Chart::Root {
    kind: ChartKind::Area,
    renderer: ChartRenderer::Auto,
    canvas_threshold: 1_500,
    max_points: Some(200),
    smooth: true,
    width: 680.0,
    height: 300.0,
    series,
    Chart::Header {
        Chart::Title { "Annual Revenue vs. Expenses" }
    }
    Chart::Canvas {}
    Chart::Legend {}
    Chart::Tooltip {}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `Chart::Root` | `Chart::RootProps` | Top-level chart state container providing scale, series visibility, and hover context. |
| `Chart::Header` | `Chart::HeaderProps` | Header bar aligning chart title and summary metrics. |
| `Chart::Title` | `Chart::TitleProps` | Semantic `<figcaption>` title for the chart figure. |
| `Chart::Canvas` | `Chart::CanvasProps` | Renders the SVG or HTML5 `<canvas>` plot area. |
| `Chart::Legend` | `Chart::LegendProps` | Interactive legend chips that toggle individual series visibility. |
| `Chart::Tooltip` | `Chart::TooltipProps` | Pointer-tracked tooltip displaying active datum values. |

## Props & API Reference

### `Chart::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `kind` | `ReadSignal<ChartKind>` | `ChartKind::Line` | Visualization type (`Line`, `Bar`, `StackedBar`, `Area`, `Pie`, `Scatter`, `Sparkline`, `Candlestick`). |
| `renderer` | `ReadSignal<ChartRenderer>` | `ChartRenderer::Svg` | Rendering backend (`Svg`, `Canvas`, or `Auto`). |
| `canvas_threshold` | `usize` | `1_500` | Point count threshold above which `ChartRenderer::Auto` switches to `<canvas>`. |
| `max_points` | `Option<usize>` | `None` | Optional Largest-Triangle-Three-Buckets (LTTB) downsampling cap per series (`>= 3`). |
| `smooth` | `bool` | `false` | Smooth cubic Bezier interpolation for `Line`, `Area`, and `Sparkline`. |
| `show_grid` | `bool` | `true` | Render horizontal gridlines on Cartesian charts. |
| `show_axes` | `bool` | `true` | Render X and Y axis tick labels on Cartesian charts. |
| `inner_radius` | `f64` | `0.0` | Inner cutout ratio (`0.0..=0.85`) for `ChartKind::Pie` (0.0 = Pie, 0.62 = Donut). |
| `series` | `ReadSignal<Vec<ChartSeries>>` | `vec![]` | Series data for Line, Area, Bar, StackedBar, Pie, Scatter, and Sparkline. |
| `candles` | `ReadSignal<Vec<CandlePoint>>` | `vec![]` | OHLC bar data for `ChartKind::Candlestick`. |
| `width` | `f64` | `600.0` | Logical chart width in pixels. |
| `height` | `f64` | `260.0` | Logical chart height in pixels. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `ChartKind` | `Line`, `Area`, `Bar`, `StackedBar`, `Pie`, `Scatter`, `Sparkline`, `Candlestick` |
| `ChartRenderer` | `Svg`, `Canvas`, `Auto` |

## Included Examples

- **Main (`Interactive Playground`)**: Live switcher across Area, Line, Bar, Stacked Bar, Donut, Candlestick, and Scatter with SVG/Canvas toggle and legend series toggling.
- **Large Dataset (`5,000-Point Telemetry`)**: Demonstrates `ChartRenderer::Auto` (`canvas_threshold: 1_500`) and interactive LTTB downsampling (`Raw` / `180` / `60` points).
- **Sparklines & KPI (`Executive Metric Grid`)**: Four compact KPI cards embedding minimal `ChartKind::Sparkline` charts with `show_grid: false` and `show_axes: false`.
- **Donut & Pie (`Proportional Breakdown`)**: Interactive `inner_radius` presets (`Pie 0.0`, `Donut 0.62`, `Ring 0.78`) and multi-dataset switching.
- **Financial OHLC (`Candlestick Terminal`)**: `ChartKind::Candlestick` with `10D` / `20D` / `30D` session windows and live Open/High/Low/Close header metrics.

## Styling & Data Attributes

| Attribute | Description |
| :--- | :--- |
| `data-chart-canvas` | Applied to the rendered `<svg>` or `<canvas>` plot element. |
| `data-kind` | Active chart kind (`line`, `area`, `bar`, `stacked-bar`, `pie`, `scatter`, `sparkline`, `candlestick`). |
| `data-renderer` | Active backend (`svg` or `canvas`). |
| `data-chart-legend-item` | Series name on each interactive legend toggle button. |

## Accessibility & Keyboard

- Semantic `<figure>` + `<figcaption>` structure via `Chart::Root` and `Chart::Title`.
- Legend controls are keyboard-focusable `<button>` elements with `aria-pressed` state.
