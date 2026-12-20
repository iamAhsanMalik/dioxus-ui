use dioxus::prelude::*;
use dioxus_components::Chart;
use dioxus_components::chart::{ChartKind, ChartPoint, ChartRenderer, ChartSeries};

fn spark_series(name: &str, values: &[f64], color: &str) -> Vec<ChartSeries> {
    let pts = values
        .iter()
        .enumerate()
        .map(|(i, &v)| ChartPoint::new(format!("D{}", i + 1), v))
        .collect();
    vec![ChartSeries::new(name, pts).with_color(color)]
}

#[component]
pub fn Demo() -> Element {
    type KpiCard = (&'static str, &'static str, &'static str, bool, &'static [f64], &'static str);
    let cards: &[KpiCard] = &[
        (
            "Monthly Recurring Revenue",
            "$148.2k",
            "+14.2%",
            true,
            &[98.0, 104.0, 101.0, 112.0, 119.0, 125.0, 131.0, 128.0, 139.0, 148.2],
            "#5e6ad2",
        ),
        (
            "Daily Active Workspaces",
            "12,840",
            "+9.6%",
            true,
            &[9.4, 9.8, 10.1, 10.5, 10.3, 11.2, 11.8, 12.1, 12.4, 12.8],
            "#10b981",
        ),
        (
            "API P95 Latency",
            "41 ms",
            "-18.0%",
            true,
            &[64.0, 61.0, 58.0, 55.0, 52.0, 49.0, 47.0, 45.0, 43.0, 41.0],
            "#0ea5e9",
        ),
        (
            "5xx Error Rate",
            "0.14%",
            "+0.03%",
            false,
            &[0.09, 0.11, 0.08, 0.10, 0.12, 0.11, 0.13, 0.15, 0.12, 0.14],
            "#f43f5e",
        ),
    ];

    rsx! {
        div { class: "grid w-full max-w-4xl grid-cols-1 gap-4 sm:grid-cols-2",
            for (title, value, delta, positive, data, color) in cards.iter().copied() {
                div {
                    key: "{title}",
                    class: "flex flex-col gap-3 rounded-xl border border-border bg-surface p-4 shadow-sm",
                    div { class: "flex items-start justify-between gap-2",
                        div {
                            p { class: "m-0 text-xs font-medium text-foreground-muted", "{title}" }
                            p { class: "mt-1 mb-0 font-mono text-xl font-semibold tabular-nums text-foreground",
                                "{value}"
                            }
                        }
                        span {
                            class: if positive {
                                "rounded-full border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] font-semibold text-[var(--secondary-success-color)]"
                            } else {
                                "rounded-full border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] font-semibold text-rose-500"
                            },
                            "{delta}"
                        }
                    }
                    Chart::Root {
                        kind: ChartKind::Sparkline,
                        renderer: ChartRenderer::Svg,
                        smooth: true,
                        show_grid: false,
                        show_axes: false,
                        width: 300.0,
                        height: 68.0,
                        series: spark_series(title, data, color),
                        Chart::Canvas {}
                        Chart::Tooltip {}
                    }
                }
            }
        }
    }
}
