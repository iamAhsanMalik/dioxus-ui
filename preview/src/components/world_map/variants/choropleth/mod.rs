use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_components::world_map::{
    ChoroplethScale, InspectorPlacement, MapCamera, MapMarker, MapProjection, MapRegion, MapTheme,
    PinnedCountryCallout,
};
use dioxus_components::WorldMap;

fn pill_cls(active: bool) -> &'static str {
    if active {
        "rounded-md border border-border-strong bg-surface px-2.5 py-1 text-xs font-semibold text-foreground shadow-xs"
    } else {
        "rounded-md border border-transparent px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground"
    }
}

#[component]
pub fn Demo() -> Element {
    let mut scale = use_signal(|| ChoroplethScale::Linear);
    let mut active_region = use_signal(|| MapRegion::World);
    let projection = use_signal(|| MapProjection::Flat);
    let mut camera = use_signal(|| MapCamera {
        lon: 15.0,
        lat: 20.0,
        zoom: 1.0,
    });

    let values = HashMap::from([
        ("United States of America".to_string(), 96.0),
        ("Germany".to_string(), 82.0),
        ("United Kingdom".to_string(), 79.0),
        ("Japan".to_string(), 85.0),
        ("Malaysia".to_string(), 74.0),
        ("Singapore".to_string(), 91.0),
        ("Australia".to_string(), 68.0),
        ("Brazil".to_string(), 54.0),
        ("India".to_string(), 69.0),
        ("France".to_string(), 75.0),
        ("Canada".to_string(), 73.0),
        ("South Korea".to_string(), 84.0),
        ("Netherlands".to_string(), 77.0),
        ("United Arab Emirates".to_string(), 72.0),
        ("Indonesia".to_string(), 58.0),
        ("Sweden".to_string(), 71.0),
    ]);

    let markers = vec![
        MapMarker::new("kl", "Kuala Lumpur Edge", 101.6869, 3.1390)
            .with_value(74.0)
            .with_color("#10b981"),
        MapMarker::new("fra", "Frankfurt EU-Central", 8.6821, 50.1109)
            .with_value(82.0)
            .with_color("#6366f1"),
        MapMarker::new("iad", "Virginia US-East", -77.4874, 39.0438)
            .with_value(96.0)
            .with_color("#6366f1"),
        MapMarker::new("nrt", "Tokyo AP-Northeast", 139.6917, 35.6895)
            .with_value(85.0)
            .with_color("#f59e0b"),
        MapMarker::new("dxb", "Dubai ME-Central", 55.2708, 25.2048)
            .with_value(72.0)
            .with_color("#ec4899"),
    ];

    let callouts = vec![
        PinnedCountryCallout {
            name: "Malaysia".to_string(),
            code: "MY".to_string(),
            lon: 101.6869,
            lat: 3.1390,
            primary_metric: "74 pts".to_string(),
            secondary_metric: Some("APAC Hub".to_string()),
            color: Some("#10b981".to_string()),
        },
        PinnedCountryCallout {
            name: "Germany".to_string(),
            code: "DE".to_string(),
            lon: 10.4515,
            lat: 51.1657,
            primary_metric: "82 pts".to_string(),
            secondary_metric: Some("EU Core".to_string()),
            color: Some("#6366f1".to_string()),
        },
    ];

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 56rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-1",
                    style: "display: flex; flex-wrap: wrap; gap: 0.25rem;",
                    for (label , next_scale) in [
                        ("Linear", ChoroplethScale::Linear),
                        ("Log", ChoroplethScale::Log),
                        ("Quantile", ChoroplethScale::Quantile),
                    ] {
                        button {
                            r#type: "button",
                            class: pill_cls(scale() == next_scale),
                            style: "cursor: pointer; white-space: nowrap;",
                            onclick: move |_| scale.set(next_scale),
                            "{label}"
                        }
                    }
                }
                div {
                    class: "rounded-lg border border-border bg-surface-subtle p-1",
                    style: "display: flex; flex-wrap: wrap; gap: 0.25rem;",
                    for (label , region) in [
                        ("World", MapRegion::World),
                        ("SE Asia", MapRegion::SoutheastAsia),
                        ("Europe", MapRegion::Europe),
                        ("N. America", MapRegion::NorthAmerica),
                        ("East Asia", MapRegion::EastAsia),
                        ("MENA", MapRegion::Mena),
                    ] {
                        button {
                            r#type: "button",
                            class: pill_cls(active_region() == region),
                            style: "cursor: pointer; white-space: nowrap;",
                            onclick: move |_| {
                                active_region.set(region);
                                let next_cam = region.camera(projection(), 860.0, 390.0);
                                camera.set(next_cam);
                            },
                            "{label}"
                        }
                    }
                }
            }

            WorldMap::Root {
                class: "dx-world-map",
                projection: Some(projection),
                camera: Some(camera),
                initial_theme: MapTheme::AppleDark,
                choropleth_scale: scale(),
                country_values: values,
                markers,
                pinned_callouts: callouts,
                show_country_labels: true,
                width: 860.0,
                height: 390.0,
                WorldMap::Controls {}
                WorldMap::Canvas {}
                WorldMap::Legend {}
                WorldMap::Tooltip {}
                WorldMap::CountryCard { placement: InspectorPlacement::TopRight }
            }
        }
    }
}
