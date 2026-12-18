Chart renders pure-SVG Line, Bar, Area, Pie, and Candlestick visualizations with interactive tooltips and zero `document::eval`.

## Component Structure

```rust
Chart {
    kind: ChartKind::Line,
    series,
    ChartHeader { ChartTitle { "Monthly Traffic" } }
    ChartCanvas {}
    ChartLegend {}
    ChartTooltip {}
}
```
