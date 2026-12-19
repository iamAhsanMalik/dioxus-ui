use dioxus::prelude::*;
use dioxus_components::chart::{
    CandlePoint, Chart, ChartCanvas, ChartHeader, ChartKind, ChartLegend, ChartPoint,
    ChartRenderer, ChartSeries, ChartTitle, ChartTooltip,
};

fn pill_class(active: bool) -> &'static str {
    if active {
        "rounded-md border border-border-strong bg-surface px-2.5 py-1 text-xs font-semibold text-foreground shadow-xs"
    } else {
        "rounded-md border border-transparent bg-transparent px-2.5 py-1 text-xs font-medium text-foreground-muted transition-colors hover:text-foreground"
    }
}

#[component]
pub fn Demo() -> Element {
    let mut renderer = use_signal(|| ChartRenderer::Svg);
    let mut kind = use_signal(|| ChartKind::Area);

    let time_series = vec![
        ChartSeries::new(
            "Revenue",
            vec![
                ChartPoint::new("Jan", 142.0),
                ChartPoint::new("Feb", 168.0),
                ChartPoint::new("Mar", 195.0),
                ChartPoint::new("Apr", 184.0),
                ChartPoint::new("May", 232.0),
                ChartPoint::new("Jun", 258.0),
                ChartPoint::new("Jul", 244.0),
                ChartPoint::new("Aug", 289.0),
                ChartPoint::new("Sep", 312.0),
                ChartPoint::new("Oct", 298.0),
                ChartPoint::new("Nov", 346.0),
                ChartPoint::new("Dec", 384.0),
            ],
        )
        .with_color("#2563eb"),
        ChartSeries::new(
            "Expenses",
            vec![
                ChartPoint::new("Jan", 88.0),
                ChartPoint::new("Feb", 96.0),
                ChartPoint::new("Mar", 112.0),
                ChartPoint::new("Apr", 104.0),
                ChartPoint::new("May", 126.0),
                ChartPoint::new("Jun", 134.0),
                ChartPoint::new("Jul", 129.0),
                ChartPoint::new("Aug", 148.0),
                ChartPoint::new("Sep", 156.0),
                ChartPoint::new("Oct", 152.0),
                ChartPoint::new("Nov", 168.0),
                ChartPoint::new("Dec", 182.0),
            ],
        )
        .with_color("#10b981"),
    ];

    let donut_series = vec![ChartSeries::new(
        "Revenue Mix",
        vec![
            ChartPoint::new("Enterprise", 420.0),
            ChartPoint::new("Pro Teams", 285.0),
            ChartPoint::new("Self-Serve", 190.0),
            ChartPoint::new("Usage API", 135.0),
        ],
    )];

    let candles = vec![
        CandlePoint::new("D1", 142.0, 151.0, 138.0, 148.5),
        CandlePoint::new("D2", 148.5, 156.0, 145.0, 154.0),
        CandlePoint::new("D3", 154.0, 158.0, 147.0, 149.2),
        CandlePoint::new("D4", 149.2, 162.5, 148.0, 160.8),
        CandlePoint::new("D5", 160.8, 169.0, 157.5, 166.4),
        CandlePoint::new("D6", 166.4, 171.2, 159.0, 161.5),
        CandlePoint::new("D7", 161.5, 174.0, 160.0, 172.8),
        CandlePoint::new("D8", 172.8, 181.5, 170.0, 179.4),
        CandlePoint::new("D9", 179.4, 183.0, 171.5, 174.0),
        CandlePoint::new("D10", 174.0, 188.0, 173.0, 186.2),
    ];

    let active_kind = kind();
    let active_renderer = renderer();
    let active_series = if active_kind == ChartKind::Pie {
        donut_series
    } else {
        time_series
    };

    let (title, subtitle) = match active_kind {
        ChartKind::Pie => ("Revenue Mix by Tier", "$1.03M ARR"),
        ChartKind::Candlestick => ("DXUI Index — OHLC", "+31.1% 10D"),
        _ => ("Annual Revenue vs. Expenses", "$3.05M YTD · +28.4%"),
    };

    rsx! {
        div { class: "flex w-full max-w-4xl flex-col gap-4 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex flex-wrap items-center justify-between gap-2.5",
                div {
                    role: "group",
                    aria_label: "Chart type",
                    class: "inline-flex flex-wrap items-center gap-1 rounded-lg border border-border bg-surface-subtle p-1",
                    button {
                        r#type: "button",
                        class: pill_class(active_kind == ChartKind::Area),
                        onclick: move |_| kind.set(ChartKind::Area),
                        "Area"
                    }
                    button {
                        r#type: "button",
                        class: pill_class(active_kind == ChartKind::Line),
                        onclick: move |_| kind.set(ChartKind::Line),
                        "Line"
                    }
                    button {
                        r#type: "button",
                        class: pill_class(active_kind == ChartKind::Bar),
                        onclick: move |_| kind.set(ChartKind::Bar),
                        "Bar"
                    }
                    button {
                        r#type: "button",
                        class: pill_class(active_kind == ChartKind::StackedBar),
                        onclick: move |_| kind.set(ChartKind::StackedBar),
                        "Stacked"
                    }
                    button {
                        r#type: "button",
                        class: pill_class(active_kind == ChartKind::Pie),
                        onclick: move |_| kind.set(ChartKind::Pie),
                        "Donut"
                    }
                    button {
                        r#type: "button",
                        class: pill_class(active_kind == ChartKind::Candlestick),
                        onclick: move |_| kind.set(ChartKind::Candlestick),
                        "Candlestick"
                    }
                    button {
                        r#type: "button",
                        class: pill_class(active_kind == ChartKind::Scatter),
                        onclick: move |_| kind.set(ChartKind::Scatter),
                        "Scatter"
                    }
                }
                div {
                    role: "group",
                    aria_label: "Chart renderer",
                    class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-1",
                    button {
                        r#type: "button",
                        class: pill_class(active_renderer == ChartRenderer::Svg),
                        onclick: move |_| renderer.set(ChartRenderer::Svg),
                        "SVG"
                    }
                    button {
                        r#type: "button",
                        class: pill_class(active_renderer == ChartRenderer::Canvas),
                        onclick: move |_| renderer.set(ChartRenderer::Canvas),
                        "Canvas"
                    }
                }
            }
            Chart {
                kind,
                renderer,
                smooth: true,
                width: 680.0,
                height: 300.0,
                inner_radius: 0.62,
                series: active_series,
                candles,
                ChartHeader {
                    ChartTitle { "{title}" }
                    span { class: "font-mono text-xs font-semibold tabular-nums text-emerald-500",
                        "{subtitle}"
                    }
                }
                ChartCanvas {}
                if active_kind != ChartKind::Candlestick {
                    ChartLegend {}
                }
                ChartTooltip {}
            }
        }
    }
}
