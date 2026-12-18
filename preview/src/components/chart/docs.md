# Chart

High-speed headless charting component supporting **Line**, **Bar**, **StackedBar**, **Area**, **Pie/Donut**, **Scatter**, **Sparkline**, and **Candlestick** visualizations.

- **Hybrid rendering**: `ChartRenderer::Svg` (default, full SSR + DOM/ARIA), `ChartRenderer::Canvas` (HiDPI HTML5 `<canvas>` via typed `web_sys`, zero `document::eval`), and `ChartRenderer::Auto` (switches automatically above `canvas_threshold`).
- **Large dataset support**: Optional `max_points` enables pure-Rust LTTB downsampling preserving visual peaks and valleys.
- **Interactive polish**: Smooth cubic Bezier curves (`smooth: true`), nice axis ticks, hover crosshair guide, and clickable legend series toggling.
