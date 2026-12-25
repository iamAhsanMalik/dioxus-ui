use dioxus::prelude::*;
use dioxus_components::select::{Select, SelectOption};
use dioxus_components::world_map::{
    compass_direction, distance_km, distance_miles, distance_nautical_miles,
    estimated_transit_hours, initial_bearing_deg, port_presets, InspectorPlacement, MapCamera,
    MapMarker, MapProjection, MapRoute, MapTheme, RouteMode,
};
use dioxus_components::WorldMap;
use dioxus_icons::lucide::ArrowLeftRight;

fn pill_cls(active: bool) -> &'static str {
    if active {
        "rounded-md border border-border-strong bg-surface px-2.5 py-1 text-xs font-semibold text-foreground shadow-xs"
    } else {
        "rounded-md border border-transparent px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground"
    }
}

fn format_transit(hours: f64) -> String {
    if hours < 48.0 {
        format!("{hours:.1} hrs")
    } else {
        let days = hours / 24.0;
        format!("{days:.1} days")
    }
}

#[component]
pub fn Demo() -> Element {
    let ports = port_presets();
    let mut origin_idx = use_signal(|| 0usize);
    let mut dest_idx = use_signal(|| 2usize);
    let mut mode = use_signal(|| RouteMode::Sea);
    let mut projection = use_signal(|| MapProjection::Flat);
    let camera = use_signal(|| MapCamera {
        lon: 45.0,
        lat: 20.0,
        zoom: 1.0,
    });

    let origin_val = use_memo(move || Some(origin_idx()));
    let dest_val = use_memo(move || Some(dest_idx()));
    let origin = ports[origin_idx().min(ports.len() - 1)].clone();
    let dest = ports[dest_idx().min(ports.len() - 1)].clone();
    let km = distance_km(origin.lon, origin.lat, dest.lon, dest.lat);
    let nm = distance_nautical_miles(origin.lon, origin.lat, dest.lon, dest.lat);
    let mi = distance_miles(origin.lon, origin.lat, dest.lon, dest.lat);
    let bearing = initial_bearing_deg(origin.lon, origin.lat, dest.lon, dest.lat);
    let dir = compass_direction(bearing);
    let transit = format_transit(estimated_transit_hours(km, mode()));

    let route = MapRoute::new("active-lane", origin.clone(), dest.clone())
        .with_label(format!("{} -> {}", origin.name, dest.name))
        .with_mode(mode())
        .with_animated(true);

    let markers = vec![
        MapMarker::new("origin-hub", origin.name.clone(), origin.lon, origin.lat)
            .with_value(85.0)
            .with_color("#10b981"),
        MapMarker::new("dest-hub", dest.name.clone(), dest.lon, dest.lat)
            .with_value(95.0)
            .with_color("#6366f1"),
    ];

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 56rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { class: "dx-world-map-route-controls",
                div { id: "wm-origin", style: "display: flex; flex-direction: column; gap: 0.25rem;",
                    span { class: "text-xs font-medium text-foreground-muted", "Origin Hub" }
                    Select::<usize> {
                        width: "100%",
                        value: Some(origin_val.into()),
                        on_value_change: move |next: Option<usize>| {
                            if let Some(idx) = next {
                                origin_idx.set(idx);
                            }
                        },
                        for (idx , p) in ports.iter().enumerate() {
                            SelectOption::<usize> { index: idx, value: idx, text_value: p.name.clone(),
                                "{p.name}"
                            }
                        }
                    }
                }
                div { style: "display: flex; align-items: flex-end; justify-content: center;",
                    button {
                        r#type: "button",
                        "aria-label": "Swap origin and destination",
                        class: "rounded-md border border-border bg-surface-subtle p-2 text-foreground-muted hover:text-foreground",
                        style: "cursor: pointer;",
                        onclick: move |_| {
                            let o = origin_idx();
                            let d = dest_idx();
                            origin_idx.set(d);
                            dest_idx.set(o);
                        },
                        ArrowLeftRight { size: "15" }
                    }
                }
                div { id: "wm-dest", style: "display: flex; flex-direction: column; gap: 0.25rem;",
                    span { class: "text-xs font-medium text-foreground-muted", "Destination Hub" }
                    Select::<usize> {
                        width: "100%",
                        value: Some(dest_val.into()),
                        on_value_change: move |next: Option<usize>| {
                            if let Some(idx) = next {
                                dest_idx.set(idx);
                            }
                        },
                        for (idx , p) in ports.iter().enumerate() {
                            SelectOption::<usize> { index: idx, value: idx, text_value: p.name.clone(),
                                "{p.name}"
                            }
                        }
                    }
                }
                div { class: "dx-world-map-freight-col", style: "display: flex; flex-direction: column; gap: 0.25rem;",
                    span { class: "text-xs font-medium text-foreground-muted", "Freight Mode" }
                    div {
                        class: "rounded-lg border border-border bg-surface-subtle p-1",
                        style: "display: flex; align-items: center; gap: 0.25rem;",
                        for (label , next_mode) in [
                            ("Sea", RouteMode::Sea),
                            ("Air", RouteMode::Air),
                            ("Express", RouteMode::Express),
                        ] {
                            button {
                                r#type: "button",
                                class: pill_cls(mode() == next_mode),
                                style: "cursor: pointer; white-space: nowrap;",
                                onclick: move |_| mode.set(next_mode),
                                "{label}"
                            }
                        }
                    }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3.5 py-2.5",
                style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.875rem;",
                    span {
                        class: "font-mono text-xs font-semibold tabular-nums text-foreground",
                        "data-shipment-distance": "{km:.0}",
                        "{km:.0} km"
                    }
                    span { class: "font-mono text-xs tabular-nums text-foreground-muted",
                        "{nm:.0} nm · {mi:.0} mi"
                    }
                    span { class: "font-mono text-xs tabular-nums text-foreground-muted",
                        "{bearing:.0}° {dir}"
                    }
                    span { class: "font-mono text-xs tabular-nums text-foreground",
                        "ETA: {transit}"
                    }
                }
                div {
                    class: "rounded-lg border border-border bg-surface p-1",
                    style: "display: flex; align-items: center; gap: 0.25rem;",
                    button {
                        r#type: "button",
                        class: pill_cls(projection() == MapProjection::Flat),
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| projection.set(MapProjection::Flat),
                        "Flat"
                    }
                    button {
                        r#type: "button",
                        class: pill_cls(projection() == MapProjection::Globe),
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| projection.set(MapProjection::Globe),
                        "Globe"
                    }
                }
            }

            WorldMap::Root {
                class: "dx-world-map",
                projection: Some(projection),
                camera: Some(camera),
                initial_theme: MapTheme::AppleDark,
                show_country_labels: true,
                routes: vec![route],
                markers,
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
