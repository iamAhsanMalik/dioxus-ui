use dioxus::prelude::*;
use dioxus_components::chart::{ChartKind, ChartSeries, DataPoint, RendererMode};
use dioxus_components::Chart;

#[component]
pub fn Demo() -> Element {
    let points: Vec<DataPoint> = (0..1200)
        .map(|i| {
            let x = i as f64;
            let val = 120.0 + (x * 0.045).sin() * 38.0 + (x * 0.17).cos() * 14.0 + x * 0.03;
            DataPoint::new(format!("T{i}"), (val * 10.0).round() / 10.0)
        })
        .collect();

    let series = vec![ChartSeries::new("Requests / sec", points)];

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 52rem;",
            Chart::Root {
                kind: ChartKind::Line,
                renderer: RendererMode::Auto,
                max_points: Some(120),
                series,
                Chart::Header {
                    Chart::Title { "1,200-Point Telemetry (LTTB Downsampled)" }
                }
                Chart::Canvas {}
                Chart::Legend {}
                Chart::Tooltip {}
            }
        }
    }
}
