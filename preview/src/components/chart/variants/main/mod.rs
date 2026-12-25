use dioxus::prelude::*;
use dioxus_components::chart::{
    Candle, ChartKind, ChartSeries, CurveKind, DataPoint, RendererMode,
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

    let series = vec![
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

    let candles = vec![
        Candle::new("Mon", 182.0, 191.0, 178.5, 189.0),
        Candle::new("Tue", 189.0, 196.5, 185.0, 194.2),
        Candle::new("Wed", 194.2, 197.0, 186.0, 188.4),
        Candle::new("Thu", 188.4, 202.0, 187.5, 200.6),
        Candle::new("Fri", 200.6, 208.5, 196.0, 205.8),
        Candle::new("Sat", 205.8, 211.0, 201.0, 203.2),
        Candle::new("Sun", 203.2, 216.0, 202.0, 214.5),
    ];

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 52rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-1",
                    style: "display: flex; flex-wrap: wrap; gap: 0.25rem;",
                    for (label , next_kind) in [
                        ("Area", ChartKind::Area),
                        ("Line", ChartKind::Line),
                        ("Bar", ChartKind::Bar),
                        ("Stacked", ChartKind::StackedBar),
                        ("Donut", ChartKind::Donut),
                        ("Candlestick", ChartKind::Candlestick),
                    ] {
                        button {
                            r#type: "button",
                            class: pill_cls(kind() == next_kind),
                            style: "cursor: pointer; white-space: nowrap;",
                            onclick: move |_| kind.set(next_kind),
                            "{label}"
                        }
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

            Chart::Root {
                kind: kind(),
                renderer: renderer(),
                curve: CurveKind::Monotone,
                series,
                candles,
                Chart::Header {
                    Chart::Title { "SaaS Financial Telemetry ($K)" }
                }
                Chart::Canvas {}
                Chart::Legend {}
                Chart::Tooltip {}
            }
        }
    }
}
