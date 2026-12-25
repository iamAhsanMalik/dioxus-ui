use dioxus::prelude::*;
use dioxus_components::chart::{ChartKind, NumericSeries, RendererMode, ValueFormatter};
use dioxus_components::Chart;

fn pill_cls(active: bool) -> &'static str {
    if active {
        "rounded-md border border-border-strong bg-surface px-2.5 py-1 text-xs font-semibold text-foreground shadow-xs"
    } else {
        "rounded-md border border-transparent px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground"
    }
}

#[component]
pub fn Demo() -> Element {
    let mut point_count = use_signal(|| 2_000usize);
    let mut brush_range = use_signal(|| None::<(usize, usize)>);

    let count = point_count();
    let numeric_series = use_memo(move || {
        let n = point_count();
        let mut rps = Vec::with_capacity(n);
        let mut p95 = Vec::with_capacity(n);
        for i in 0..n {
            let x = i as f64;
            let wave = 140.0
                + (x * 0.018).sin() * 44.0
                + (x * 0.095).cos() * 16.0
                + (x / n as f64) * 55.0;
            let lat = 62.0 + (x * 0.025).cos() * 18.0 + (x * 0.14).sin() * 7.0;
            rps.push((wave * 10.0).round() / 10.0);
            p95.push((lat * 10.0).round() / 10.0);
        }
        vec![
            NumericSeries::new("Requests / sec", rps),
            NumericSeries::new("P95 Latency (ms)", p95),
        ]
    });

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 54rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-1",
                    style: "display: flex; gap: 0.25rem;",
                    for (label , n) in [
                        ("2,000 pts", 2_000usize),
                        ("10,000 pts", 10_000usize),
                        ("50,000 pts", 50_000usize),
                    ] {
                        button {
                            r#type: "button",
                            class: pill_cls(count == n),
                            style: "cursor: pointer; white-space: nowrap;",
                            onclick: move |_| {
                                brush_range.set(None);
                                point_count.set(n);
                            },
                            "{label}"
                        }
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.5rem;",
                    if brush_range().is_some() {
                        button {
                            r#type: "button",
                            class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground",
                            style: "cursor: pointer;",
                            onclick: move |_| brush_range.set(None),
                            "Reset Zoom"
                        }
                    }
                    span { class: "font-mono text-xs text-foreground-muted",
                        "Columnar NumericSeries · Auto Canvas2D · LTTB(240)"
                    }
                }
            }

            Chart::Root {
                class: "dx-chart",
                kind: ChartKind::Line,
                renderer: RendererMode::Auto,
                numeric_series: numeric_series(),
                max_points: Some(240),
                brush_enabled: true,
                brush_range: Some(brush_range),
                width: 720.0,
                height: 260.0,
                y_formatter: Some(ValueFormatter::compact()),
                Chart::Header {
                    Chart::Title {
                        description: "Above 1,500 buckets, RendererMode::Auto automatically hands off to HiDPI HTML5 Canvas2D".to_string(),
                        "{count} Points — Adaptive Canvas2D & LTTB Downsampling"
                    }
                    Chart::Legend {}
                }
                Chart::Canvas {}
                Chart::Tooltip {}
            }
        }
    }
}
