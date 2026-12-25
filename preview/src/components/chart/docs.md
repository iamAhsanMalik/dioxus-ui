# Chart

Powered by [`adoreka-charts`](https://crates.io/crates/adoreka-charts) — 16 accessible SVG & HTML5 Canvas2D chart types, financial indicators (SMA, EMA, Bollinger Bands, VWAP), interactive brush zoom, LTTB downsampling, and SVG/PNG/CSV export.

## Quick Start

```rust
use dioxus::prelude::*;
use dioxus_components::chart::{ChartKind, ChartSeries, CurveKind, DataPoint};
use dioxus_components::Chart;

#[component]
fn RevenueChart() -> Element {
    let series = vec![ChartSeries::new(
        "Revenue",
        vec![
            DataPoint::new("Jan", 142.0),
            DataPoint::new("Feb", 168.0),
            DataPoint::new("Mar", 195.0),
        ],
    )];

    rsx! {
        Chart::Root {
            kind: ChartKind::Area,
            series,
            curve: CurveKind::Monotone,
            Chart::Header {
                Chart::Title { "Monthly Revenue ($K)" }
            }
            Chart::Canvas {}
            Chart::Legend {}
            Chart::Tooltip {}
        }
    }
}
```
