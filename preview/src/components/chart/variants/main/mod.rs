use super::super::component::{
    Chart, ChartCanvas, ChartHeader, ChartKind, ChartLegend, ChartPoint, ChartSeries, ChartTitle,
    ChartTooltip,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut kind = use_signal(|| ChartKind::Bar);
    let series = vec![ChartSeries::new(
        "Revenue",
        vec![
            ChartPoint::new("Jan", 42.0),
            ChartPoint::new("Feb", 68.0),
            ChartPoint::new("Mar", 55.0),
            ChartPoint::new("Apr", 91.0),
        ],
    )];

    rsx! {
        div { style: "width: 100%; max-width: 36rem; display: flex; flex-direction: column; gap: 0.75rem;",
            div { style: "display: flex; gap: 0.5rem;",
                button { r#type: "button", onclick: move |_| kind.set(ChartKind::Bar), "Bar" }
                button { r#type: "button", onclick: move |_| kind.set(ChartKind::Line), "Line" }
                button { r#type: "button", onclick: move |_| kind.set(ChartKind::Area), "Area" }
                button { r#type: "button", onclick: move |_| kind.set(ChartKind::Pie), "Pie" }
            }
            Chart {
                kind: kind(),
                series,
                ChartHeader { ChartTitle { "Quarterly Revenue" } }
                ChartCanvas {}
                ChartLegend {}
                ChartTooltip {}
            }
        }
    }
}
