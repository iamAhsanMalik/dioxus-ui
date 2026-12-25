use dioxus::prelude::*;
use dioxus_components::chart::{ChartKind, ChartSeries, DataPoint};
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
    let mut kind = use_signal(|| ChartKind::Donut);

    let polar_series = vec![ChartSeries::new(
        "Traffic Share",
        vec![
            DataPoint::new("Organic", 44.0),
            DataPoint::new("Direct", 26.0),
            DataPoint::new("Referral", 18.0),
            DataPoint::new("Social", 12.0),
        ],
    )];

    let radar_series = vec![
        ChartSeries::new(
            "Adoreka",
            vec![
                DataPoint::new("Speed", 96.0),
                DataPoint::new("A11y", 94.0),
                DataPoint::new("WASM Size", 92.0),
                DataPoint::new("Finance", 95.0),
                DataPoint::new("GeoMap", 98.0),
            ],
        ),
        ChartSeries::new(
            "Baseline",
            vec![
                DataPoint::new("Speed", 68.0),
                DataPoint::new("A11y", 62.0),
                DataPoint::new("WASM Size", 54.0),
                DataPoint::new("Finance", 45.0),
                DataPoint::new("GeoMap", 40.0),
            ],
        ),
    ];

    let active_kind = kind();
    let series = if active_kind == ChartKind::Radar {
        radar_series
    } else {
        polar_series
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 48rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-1",
                style: "display: inline-flex; flex-wrap: wrap; gap: 0.25rem; width: fit-content;",
                for (label , next_kind) in [
                    ("Donut", ChartKind::Donut),
                    ("Pie", ChartKind::Pie),
                    ("Radial Bar", ChartKind::RadialBar),
                    ("Radar", ChartKind::Radar),
                ] {
                    button {
                        r#type: "button",
                        class: pill_cls(active_kind == next_kind),
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| kind.set(next_kind),
                        "{label}"
                    }
                }
            }

            Chart::Root {
                class: "dx-chart",
                kind: active_kind,
                series,
                width: 600.0,
                height: 280.0,
                center_label: "$482K",
                center_sublabel: "Total ARR",
                Chart::Header {
                    Chart::Title {
                        description: "Polar & radial family — interactive slices, center KPI label, and multi-series Radar".to_string(),
                        "Acquisition & Capability Breakdown"
                    }
                    Chart::Legend {}
                }
                Chart::Canvas {}
                Chart::Tooltip {}
            }
        }
    }
}
