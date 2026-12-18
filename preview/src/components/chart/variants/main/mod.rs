use super::super::component::{
    Chart, ChartCanvas, ChartHeader, ChartKind, ChartLegend, ChartPoint, ChartRenderer,
    ChartSeries, ChartTitle, ChartTooltip,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut renderer = use_signal(|| ChartRenderer::Svg);
    let mut kind = use_signal(|| ChartKind::Line);

    let series = vec![
        ChartSeries::new(
            "Revenue",
            vec![
                ChartPoint::new("Mon", 120.0),
                ChartPoint::new("Tue", 185.0),
                ChartPoint::new("Wed", 160.0),
                ChartPoint::new("Thu", 240.0),
                ChartPoint::new("Fri", 215.0),
                ChartPoint::new("Sat", 290.0),
            ],
        ),
        ChartSeries::new(
            "Orders",
            vec![
                ChartPoint::new("Mon", 72.0),
                ChartPoint::new("Tue", 110.0),
                ChartPoint::new("Wed", 95.0),
                ChartPoint::new("Thu", 140.0),
                ChartPoint::new("Fri", 132.0),
                ChartPoint::new("Sat", 175.0),
            ],
        ),
    ];

    rsx! {
        div { style: "width: 100%; max-width: 42rem; display: flex; flex-direction: column; gap: 0.75rem;",
            div { style: "display: flex; flex-wrap: wrap; gap: 0.4rem;",
                button {
                    r#type: "button",
                    onclick: move |_| kind.set(ChartKind::Line),
                    "Line"
                }
                button {
                    r#type: "button",
                    onclick: move |_| kind.set(ChartKind::Area),
                    "Area"
                }
                button {
                    r#type: "button",
                    onclick: move |_| kind.set(ChartKind::Bar),
                    "Bar"
                }
                button {
                    r#type: "button",
                    onclick: move |_| kind.set(ChartKind::StackedBar),
                    "Stacked"
                }
                button {
                    r#type: "button",
                    onclick: move |_| kind.set(ChartKind::Scatter),
                    "Scatter"
                }
                button {
                    r#type: "button",
                    onclick: move |_| renderer.set(ChartRenderer::Svg),
                    "SVG"
                }
                button {
                    r#type: "button",
                    onclick: move |_| renderer.set(ChartRenderer::Canvas),
                    "Canvas"
                }
            }
            Chart {
                kind,
                renderer,
                smooth: true,
                series,
                ChartHeader {
                    ChartTitle { "Weekly Revenue" }
                }
                ChartCanvas {}
                ChartLegend {}
                ChartTooltip {}
            }
        }
    }
}
