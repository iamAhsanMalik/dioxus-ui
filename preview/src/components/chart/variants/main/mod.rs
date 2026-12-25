use dioxus::prelude::*;
use dioxus_components::chart::{
    Candle, ChartKind, ChartSeries, CurveKind, DataPoint, ReferenceLine, RendererMode,
    ValueFormatter,
};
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
    let mut kind = use_signal(|| ChartKind::Area);
    let mut renderer = use_signal(|| RendererMode::Svg);
    let mut brush_range = use_signal(|| None::<(usize, usize)>);

    let saas_series = vec![
        ChartSeries::new(
            "Revenue",
            vec![
                DataPoint::new("Jan", 142.0),
                DataPoint::new("Feb", 168.0),
                DataPoint::new("Mar", 195.0),
                DataPoint::new("Apr", 184.0),
                DataPoint::new("May", 224.0),
                DataPoint::new("Jun", 268.0),
                DataPoint::new("Jul", 295.0),
                DataPoint::new("Aug", 318.0),
            ],
        ),
        ChartSeries::new(
            "Expenses",
            vec![
                DataPoint::new("Jan", 96.0),
                DataPoint::new("Feb", 104.0),
                DataPoint::new("Mar", 112.0),
                DataPoint::new("Apr", 109.0),
                DataPoint::new("May", 122.0),
                DataPoint::new("Jun", 136.0),
                DataPoint::new("Jul", 141.0),
                DataPoint::new("Aug", 148.0),
            ],
        ),
    ];

    let waterfall_series = vec![ChartSeries::new(
        "Q3 P&L Bridge",
        vec![
            DataPoint::new("Gross Rev", 420.0),
            DataPoint::new("Discounts", -38.0),
            DataPoint::new("Cloud Infra", -94.0),
            DataPoint::new("OpEx", -126.0),
            DataPoint::new("Net Profit", 0.0),
        ],
    )];

    let candles = vec![
        Candle::new("Mon", 182.0, 191.0, 178.5, 189.0),
        Candle::new("Tue", 189.0, 196.5, 185.0, 194.2),
        Candle::new("Wed", 194.2, 197.0, 186.0, 188.4),
        Candle::new("Thu", 188.4, 202.0, 187.5, 200.6),
        Candle::new("Fri", 200.6, 208.5, 196.0, 205.8),
        Candle::new("Sat", 205.8, 211.0, 201.0, 203.2),
        Candle::new("Sun", 203.2, 216.0, 202.0, 214.5),
    ];

    let active_kind = kind();
    let is_waterfall = active_kind == ChartKind::Waterfall;
    let active_series = if is_waterfall {
        waterfall_series
    } else {
        saas_series
    };
    let ref_lines = if matches!(
        active_kind,
        ChartKind::Area | ChartKind::Line | ChartKind::Bar
    ) {
        vec![ReferenceLine::new(250.0).with_label("Q3 Target ($250k)")]
    } else {
        Vec::new()
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 54rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-1",
                    style: "display: flex; flex-wrap: wrap; gap: 0.25rem;",
                    for (label , next_kind) in [
                        ("Area", ChartKind::Area),
                        ("Line", ChartKind::Line),
                        ("Bar", ChartKind::Bar),
                        ("Stacked", ChartKind::StackedBar),
                        ("Horizontal", ChartKind::HorizontalBar),
                        ("Waterfall", ChartKind::Waterfall),
                        ("Donut", ChartKind::Donut),
                        ("Radar", ChartKind::Radar),
                        ("Candlestick", ChartKind::Candlestick),
                    ] {
                        button {
                            r#type: "button",
                            class: pill_cls(active_kind == next_kind),
                            style: "cursor: pointer; white-space: nowrap;",
                            onclick: move |_| {
                                brush_range.set(None);
                                kind.set(next_kind);
                            },
                            "{label}"
                        }
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.375rem;",
                    if brush_range().is_some() {
                        button {
                            r#type: "button",
                            class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface",
                            style: "cursor: pointer; white-space: nowrap;",
                            onclick: move |_| brush_range.set(None),
                            "Reset Zoom"
                        }
                    }
                    div {
                        class: "rounded-lg border border-border bg-surface-subtle p-1",
                        style: "display: flex; gap: 0.25rem;",
                        for (label , next_renderer) in [
                            ("SVG", RendererMode::Svg),
                            ("Canvas", RendererMode::Canvas),
                        ] {
                            button {
                                r#type: "button",
                                class: pill_cls(renderer() == next_renderer),
                                style: "cursor: pointer; white-space: nowrap;",
                                onclick: move |_| renderer.set(next_renderer),
                                "{label}"
                            }
                        }
                    }
                }
            }

            Chart::Root {
                class: "dx-chart",
                kind: active_kind,
                renderer: renderer(),
                curve: CurveKind::Monotone,
                series: active_series,
                candles,
                waterfall_totals: if is_waterfall { vec![4] } else { Vec::new() },
                width: 720.0,
                height: 280.0,
                show_dots: true,
                brush_enabled: true,
                brush_range: Some(brush_range),
                center_label: "$1.79M",
                center_sublabel: "YTD Revenue",
                y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
                reference_lines: ref_lines,
                Chart::Header {
                    Chart::Title {
                        description: "Drag across the plot to brush-zoom · click legend pills to filter series".to_string(),
                        "SaaS Financial Telemetry ($K)"
                    }
                    Chart::Legend {}
                }
                Chart::Canvas {}
                Chart::Tooltip {}
            }
        }
    }
}
