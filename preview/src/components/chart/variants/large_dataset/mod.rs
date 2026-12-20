use dioxus::prelude::*;
use dioxus_components::Chart;
use dioxus_components::chart::{ChartKind, ChartPoint, ChartRenderer, ChartSeries};

fn build_telemetry(points: usize) -> Vec<ChartSeries> {
    let mut cpu = Vec::with_capacity(points);
    let mut mem = Vec::with_capacity(points);

    for i in 0..points {
        let t = i as f64 / 36.0;
        let label = format!("T{i}");
        let cpu_val = 42.0 + (t.sin() * 18.0) + ((t * 2.7).cos() * 7.5) + ((i % 19) as f64 * 0.4);
        let mem_val = 58.0 + ((t * 0.6).cos() * 11.0) + ((t * 1.9).sin() * 4.0);
        cpu.push(ChartPoint::new(label.clone(), cpu_val.clamp(8.0, 96.0)));
        mem.push(ChartPoint::new(label, mem_val.clamp(20.0, 94.0)));
    }

    vec![
        ChartSeries::new("CPU %", cpu).with_color("#5e6ad2"),
        ChartSeries::new("Memory %", mem).with_color("#10b981"),
    ]
}

fn btn_cls(active: bool) -> &'static str {
    if active {
        "rounded-md border border-border-strong bg-surface px-2.5 py-1 font-mono text-[11px] font-semibold text-foreground shadow-xs"
    } else {
        "rounded-md border border-transparent px-2.5 py-1 font-mono text-[11px] text-foreground-muted hover:text-foreground"
    }
}

#[component]
pub fn Demo() -> Element {
    let mut point_count = use_signal(|| 2_500usize);
    let mut lttb_cap = use_signal(|| Some(180usize));
    let mut renderer = use_signal(|| ChartRenderer::Auto);

    let series = use_memo(move || build_telemetry(point_count()));

    rsx! {
        div { class: "flex w-full max-w-4xl flex-col gap-4 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex flex-wrap items-center justify-between gap-2.5",
                div {
                    h3 { class: "text-sm font-semibold text-foreground",
                        "High-Density Telemetry & LTTB Downsampling"
                    }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Demonstrates `ChartRenderer::Auto` (`canvas_threshold: 1_500`) paired with Largest-Triangle-Three-Buckets (`max_points`) downsampling."
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    div { class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                        for count in [1_000usize, 2_500usize, 5_000usize] {
                            button {
                                r#type: "button",
                                class: btn_cls(point_count() == count),
                                onclick: move |_| point_count.set(count),
                                "{count} pts"
                            }
                        }
                    }
                    div { class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                        for (label, cap) in [("Raw", None), ("LTTB 180", Some(180usize)), ("LTTB 60", Some(60usize))] {
                            button {
                                r#type: "button",
                                class: btn_cls(lttb_cap() == cap),
                                onclick: move |_| lttb_cap.set(cap),
                                "{label}"
                            }
                        }
                    }
                    div { class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                        for (label, r) in [("Auto", ChartRenderer::Auto), ("SVG", ChartRenderer::Svg), ("Canvas", ChartRenderer::Canvas)] {
                            button {
                                r#type: "button",
                                class: btn_cls(renderer() == r),
                                onclick: move |_| renderer.set(r),
                                "{label}"
                            }
                        }
                    }
                }
            }

            Chart::Root {
                kind: ChartKind::Line,
                renderer,
                canvas_threshold: 1_500,
                max_points: lttb_cap(),
                smooth: false,
                width: 680.0,
                height: 280.0,
                series: series(),
                Chart::Header {
                    Chart::Title { "Cluster Resource Utilization" }
                    span { class: "font-mono text-xs text-foreground-muted",
                        "{point_count()} pts/series"
                    }
                }
                Chart::Canvas {}
                Chart::Legend {}
                Chart::Tooltip {}
            }
        }
    }
}
