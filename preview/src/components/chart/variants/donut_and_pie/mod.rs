use dioxus::prelude::*;
use dioxus_components::Chart;
use dioxus_components::chart::{ChartKind, ChartPoint, ChartRenderer, ChartSeries};

fn btn_cls(active: bool) -> &'static str {
    if active {
        "rounded-md border border-border-strong bg-surface px-2.5 py-1 text-xs font-semibold text-foreground shadow-xs"
    } else {
        "rounded-md border border-transparent px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground"
    }
}

#[component]
pub fn Demo() -> Element {
    let mut inner_radius = use_signal(|| 0.62f64);
    let mut dataset = use_signal(|| 0u8);

    let (title, total_label, series) = if dataset() == 0 {
        (
            "Monthly Cloud Infrastructure Spend",
            "$42,800 / mo",
            vec![ChartSeries::new(
                "Cloud Spend",
                vec![
                    ChartPoint::new("Compute", 18_400.0),
                    ChartPoint::new("Managed DB", 11_200.0),
                    ChartPoint::new("CDN & Edge", 6_900.0),
                    ChartPoint::new("Observability", 4_100.0),
                    ChartPoint::new("Storage", 2_200.0),
                ],
            )],
        )
    } else {
        (
            "Acquisition Traffic Channels",
            "84.5k visits",
            vec![ChartSeries::new(
                "Traffic",
                vec![
                    ChartPoint::new("Organic Search", 38_200.0),
                    ChartPoint::new("GitHub & Docs", 24_600.0),
                    ChartPoint::new("Direct", 12_900.0),
                    ChartPoint::new("Social", 8_800.0),
                ],
            )],
        )
    };

    rsx! {
        div { class: "flex w-full max-w-3xl flex-col gap-4 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex flex-wrap items-center justify-between gap-2",
                div { class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-1",
                    button {
                        r#type: "button",
                        class: btn_cls((inner_radius() - 0.0).abs() < 0.01),
                        onclick: move |_| inner_radius.set(0.0),
                        "Pie (0.0)"
                    }
                    button {
                        r#type: "button",
                        class: btn_cls((inner_radius() - 0.62).abs() < 0.01),
                        onclick: move |_| inner_radius.set(0.62),
                        "Donut (0.62)"
                    }
                    button {
                        r#type: "button",
                        class: btn_cls((inner_radius() - 0.78).abs() < 0.01),
                        onclick: move |_| inner_radius.set(0.78),
                        "Ring (0.78)"
                    }
                }
                div { class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-1",
                    button {
                        r#type: "button",
                        class: btn_cls(dataset() == 0),
                        onclick: move |_| dataset.set(0),
                        "Cloud Spend"
                    }
                    button {
                        r#type: "button",
                        class: btn_cls(dataset() == 1),
                        onclick: move |_| dataset.set(1),
                        "Traffic Mix"
                    }
                }
            }

            Chart::Root {
                kind: ChartKind::Pie,
                renderer: ChartRenderer::Svg,
                inner_radius: inner_radius(),
                width: 560.0,
                height: 290.0,
                series,
                Chart::Header {
                    Chart::Title { "{title}" }
                    span { class: "font-mono text-xs font-semibold tabular-nums text-foreground-muted",
                        "{total_label}"
                    }
                }
                Chart::Canvas {}
                Chart::Legend {}
                Chart::Tooltip {}
            }
        }
    }
}
