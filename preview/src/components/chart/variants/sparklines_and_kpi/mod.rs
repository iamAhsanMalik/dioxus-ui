use dioxus::prelude::*;
use dioxus_components::chart::{ChartKind, ChartSeries, CurveKind, DataPoint};
use dioxus_components::Chart;

#[component]
pub fn Demo() -> Element {
    let cards = [
        (
            "MRR",
            "$84,200",
            "+14.2%",
            vec![52.0, 56.0, 54.0, 61.0, 67.0, 72.0, 79.0, 84.2],
        ),
        (
            "Active Seats",
            "12,480",
            "+8.6%",
            vec![9.2, 9.8, 10.1, 10.5, 11.0, 11.4, 12.1, 12.5],
        ),
        (
            "P95 Latency",
            "41 ms",
            "-18.4%",
            vec![62.0, 58.0, 55.0, 51.0, 49.0, 46.0, 43.0, 41.0],
        ),
    ];

    rsx! {
        div {
            class: "w-full",
            style: "max-width: 52rem; display: grid; grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr)); gap: 0.75rem;",
            for (title , value , delta , pts) in cards {
                div { class: "rounded-xl border border-border bg-surface p-3.5",
                    div { style: "display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 0.5rem;",
                        span { class: "text-xs font-medium text-foreground-muted", "{title}" }
                        span { class: "font-mono text-xs font-semibold text-foreground", "{delta}" }
                    }
                    div { class: "text-xl font-bold tracking-tight text-foreground", style: "margin-bottom: 0.5rem;",
                        "{value}"
                    }
                    Chart::Root {
                        class: "dx-chart",
                        kind: ChartKind::Sparkline,
                        curve: CurveKind::Monotone,
                        height: 64.0,
                        series: vec![ChartSeries::new(
                            title,
                            pts.into_iter()
                                .enumerate()
                                .map(|(i, v)| DataPoint::new(format!("W{}", i + 1), v))
                                .collect(),
                        )],
                        Chart::Canvas {}
                    }
                }
            }
        }
    }
}
