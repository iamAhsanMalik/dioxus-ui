use dioxus_components::chart::{
    CandlePoint, Chart, ChartCanvas, ChartHeader, ChartKind, ChartLegend, ChartPoint,
    ChartRenderer, ChartSeries, ChartTitle, ChartTooltip,
};
use dioxus::prelude::*;

fn pill_style(active: bool) -> &'static str {
    if active {
        "padding: 0.32rem 0.7rem; border-radius: 0.45rem; border: 1px solid var(--primary-color-7, #d4d4d8); background: var(--primary-color-1, #ffffff); color: var(--secondary-color-1, #18181b); font-size: 0.8rem; font-weight: 600; cursor: pointer; box-shadow: 0 1px 2px rgba(0,0,0,0.08);"
    } else {
        "padding: 0.32rem 0.7rem; border-radius: 0.45rem; border: 1px solid transparent; background: transparent; color: var(--secondary-color-4, #71717a); font-size: 0.8rem; font-weight: 500; cursor: pointer;"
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
        "Revenue",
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
        div { style: "width: 100%; max-width: 46rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div {
                    role: "group",
                    aria_label: "Chart type",
                    style: "display: inline-flex; flex-wrap: wrap; gap: 0.2rem; padding: 0.25rem; border-radius: 0.6rem; background: var(--primary-color-2, #f4f4f5); border: 1px solid var(--primary-color-6, #e4e4e7);",
                    button {
                        r#type: "button",
                        style: pill_style(active_kind == ChartKind::Area),
                        onclick: move |_| kind.set(ChartKind::Area),
                        "Area"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(active_kind == ChartKind::Line),
                        onclick: move |_| kind.set(ChartKind::Line),
                        "Line"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(active_kind == ChartKind::Bar),
                        onclick: move |_| kind.set(ChartKind::Bar),
                        "Bar"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(active_kind == ChartKind::StackedBar),
                        onclick: move |_| kind.set(ChartKind::StackedBar),
                        "Stacked"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(active_kind == ChartKind::Pie),
                        onclick: move |_| kind.set(ChartKind::Pie),
                        "Donut"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(active_kind == ChartKind::Candlestick),
                        onclick: move |_| kind.set(ChartKind::Candlestick),
                        "Candlestick"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(active_kind == ChartKind::Scatter),
                        onclick: move |_| kind.set(ChartKind::Scatter),
                        "Scatter"
                    }
                }
                div {
                    role: "group",
                    aria_label: "Chart renderer",
                    style: "display: inline-flex; gap: 0.2rem; padding: 0.25rem; border-radius: 0.6rem; background: var(--primary-color-2, #f4f4f5); border: 1px solid var(--primary-color-6, #e4e4e7);",
                    button {
                        r#type: "button",
                        style: pill_style(active_renderer == ChartRenderer::Svg),
                        onclick: move |_| renderer.set(ChartRenderer::Svg),
                        "SVG"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(active_renderer == ChartRenderer::Canvas),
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
                    span {
                        style: "font-size: 0.8125rem; font-weight: 600; color: #10b981; font-variant-numeric: tabular-nums;",
                        "{subtitle}"
                    }
                }
                ChartCanvas {}
                ChartLegend {}
                ChartTooltip {}
            }
        }
    }
}
