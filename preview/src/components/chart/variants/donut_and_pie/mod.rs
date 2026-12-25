use dioxus::prelude::*;
use dioxus_components::chart::{ChartKind, ChartSeries, DataPoint};
use dioxus_components::Chart;

#[component]
pub fn Demo() -> Element {
    let series = vec![ChartSeries::new(
        "Traffic Share",
        vec![
            DataPoint::new("Organic", 44.0),
            DataPoint::new("Direct", 26.0),
            DataPoint::new("Referral", 18.0),
            DataPoint::new("Social", 12.0),
        ],
    )];

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 44rem;",
            Chart::Root {
                kind: ChartKind::Donut,
                series,
                Chart::Header {
                    Chart::Title { "Acquisition Channels (%)" }
                }
                Chart::Canvas {}
                Chart::Legend {}
                Chart::Tooltip {}
            }
        }
    }
}
