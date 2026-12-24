use dioxus::prelude::*;
use dioxus_components::select::{Select, SelectOption};
use dioxus_components::WorldMap;
use dioxus_components::world_map::{
    compass_direction, country_center, distance_km, distance_miles, distance_nautical_miles,
    estimated_transit_hours, initial_bearing_deg, port_presets, MapCamera, MapRoute, RouteMode,
    WorldMapProjection, WorldMapRenderer,
};
use dioxus_icons::lucide::{ArrowLeftRight, Minus, Plus, RotateCcw};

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

fn estimate_rate_usd(km: f64, mode: RouteMode) -> f64 {
    match mode {
        RouteMode::Air => 420.0 + km * 0.42,
        RouteMode::Express => 580.0 + km * 0.65,
        RouteMode::Sea => 950.0 + km * 0.14,
    }
}

#[component]
pub fn Demo() -> Element {
    let hubs = use_hook(port_presets);
    let mut origin_idx = use_signal(|| 0usize); // Port Klang (MY)
    let mut dest_idx = use_signal(|| 2usize); // Rotterdam (NL)
    let origin_val = use_memo(move || Some(origin_idx()));
    let dest_val = use_memo(move || Some(dest_idx()));
    let mut mode = use_signal(|| RouteMode::Sea);
    let mut projection = use_signal(|| WorldMapProjection::Flat);
    let mut renderer = use_signal(|| WorldMapRenderer::Svg);
    let mut camera = use_signal(|| MapCamera {
        longitude: 48.0,
        latitude: 24.0,
        zoom: 1.05,
    });
    let mut selected_country = use_signal(|| None::<String>);

    let origin = hubs[origin_idx()].clone();
    let destination = hubs[dest_idx()].clone();

    let km = distance_km(&origin, &destination);
    let nm = distance_nautical_miles(&origin, &destination);
    let miles = distance_miles(&origin, &destination);
    let bearing = initial_bearing_deg(&origin, &destination);
    let compass = compass_direction(bearing);
    let transit_hrs = estimated_transit_hours(km, mode());
    let est_usd = estimate_rate_usd(km, mode());

    let routes = vec![
        MapRoute::new(
            "active-shipment",
            format!("{} -> {}", origin.name, destination.name),
            origin.clone(),
            destination.clone(),
        )
        .with_mode(mode()),
    ];

    let selected_info = selected_country().and_then(|c| {
        country_center(&c).map(|loc| format!("{c} ({:.1}°, {:.1}°)", loc.lat, loc.lon))
    });

    rsx! {
        div { class: "flex w-full max-w-5xl flex-col gap-4 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex flex-wrap items-center justify-between gap-2.5",
                div {
                    h3 { class: "m-0 text-sm font-semibold text-foreground",
                        "Global Shipment & Freight Route Calculator"
                    }
                    p { class: "mt-0.5 mb-0 text-xs text-foreground-muted",
                        "Great-circle geodesic distance, bearing, and transit estimation across SVG & Canvas renderers."
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    div {
                        role: "group",
                        aria_label: "Map projection",
                        class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                        button {
                            r#type: "button",
                            class: pill_cls(projection() == WorldMapProjection::Flat),
                            onclick: move |_| projection.set(WorldMapProjection::Flat),
                            "Flat"
                        }
                        button {
                            r#type: "button",
                            class: pill_cls(projection() == WorldMapProjection::Globe),
                            onclick: move |_| projection.set(WorldMapProjection::Globe),
                            "Globe"
                        }
                    }
                    div {
                        role: "group",
                        aria_label: "Map renderer",
                        class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                        button {
                            r#type: "button",
                            class: pill_cls(renderer() == WorldMapRenderer::Svg),
                            onclick: move |_| renderer.set(WorldMapRenderer::Svg),
                            "SVG"
                        }
                        button {
                            r#type: "button",
                            class: pill_cls(renderer() == WorldMapRenderer::Canvas),
                            onclick: move |_| renderer.set(WorldMapRenderer::Canvas),
                            "Canvas"
                        }
                    }
                    div { class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                        button {
                            r#type: "button",
                            aria_label: "Zoom in",
                            class: "inline-flex h-6 w-6 items-center justify-center rounded text-foreground-muted hover:bg-surface hover:text-foreground",
                            onclick: move |_| {
                                let c = camera();
                                camera.set(MapCamera { zoom: (c.zoom * 1.2).min(3.0), ..c });
                            },
                            Plus { size: "13" }
                        }
                        button {
                            r#type: "button",
                            aria_label: "Zoom out",
                            class: "inline-flex h-6 w-6 items-center justify-center rounded text-foreground-muted hover:bg-surface hover:text-foreground",
                            onclick: move |_| {
                                let c = camera();
                                camera.set(MapCamera { zoom: (c.zoom * 0.84).max(0.6), ..c });
                            },
                            Minus { size: "13" }
                        }
                        button {
                            r#type: "button",
                            aria_label: "Reset view",
                            class: "inline-flex h-6 w-6 items-center justify-center rounded text-foreground-muted hover:bg-surface hover:text-foreground",
                            onclick: move |_| {
                                camera.set(MapCamera { longitude: 48.0, latitude: 24.0, zoom: 1.05 });
                                selected_country.set(None);
                            },
                            RotateCcw { size: "12" }
                        }
                    }
                }
            }

            div { class: "dx-world-map-route-controls rounded-lg border border-border bg-surface-subtle p-3.5",
                div { class: "flex min-w-0 flex-col gap-1",
                    span { class: "text-[11px] font-semibold uppercase tracking-wider text-foreground-muted",
                        "Origin Hub"
                    }
                    div { id: "wm-origin", "data-hub-select": "origin",
                        Select::<usize> {
                            width: "100%",
                            value: Some(origin_val.into()),
                            on_value_change: move |next: Option<usize>| {
                                if let Some(idx) = next {
                                    origin_idx.set(idx);
                                }
                            },
                            for (idx, hub) in hubs.iter().enumerate() {
                                SelectOption::<usize> {
                                    index: idx,
                                    value: idx,
                                    text_value: hub.name.clone(),
                                    "{hub.name}"
                                }
                            }
                        }
                    }
                }
                div { class: "flex items-end justify-center pb-0.5",
                    button {
                        r#type: "button",
                        aria_label: "Swap origin and destination",
                        class: "inline-flex h-8 w-8 items-center justify-center rounded-md border border-border bg-surface text-foreground-muted transition-colors hover:border-border-strong hover:text-foreground",
                        onclick: move |_| {
                            let o = origin_idx();
                            let d = dest_idx();
                            origin_idx.set(d);
                            dest_idx.set(o);
                        },
                        ArrowLeftRight { size: "14" }
                    }
                }
                div { class: "flex min-w-0 flex-col gap-1",
                    span { class: "text-[11px] font-semibold uppercase tracking-wider text-foreground-muted",
                        "Destination Hub"
                    }
                    div { id: "wm-dest", "data-hub-select": "destination",
                        Select::<usize> {
                            width: "100%",
                            value: Some(dest_val.into()),
                            on_value_change: move |next: Option<usize>| {
                                if let Some(idx) = next {
                                    dest_idx.set(idx);
                                }
                            },
                            for (idx, hub) in hubs.iter().enumerate() {
                                SelectOption::<usize> {
                                    index: idx,
                                    value: idx,
                                    text_value: hub.name.clone(),
                                    "{hub.name}"
                                }
                            }
                        }
                    }
                }
                div { class: "dx-world-map-freight-col flex min-w-0 flex-col gap-1",
                    span { class: "text-[11px] font-semibold uppercase tracking-wider text-foreground-muted",
                        "Freight Mode"
                    }
                    div { class: "inline-flex items-center gap-1 rounded-md border border-border bg-surface p-0.5", style: "width: fit-content;",
                        for m in [RouteMode::Sea, RouteMode::Air, RouteMode::Express] {
                            button {
                                r#type: "button",
                                class: pill_cls(mode() == m),
                                onclick: move |_| mode.set(m),
                                match m {
                                    RouteMode::Sea => "Sea",
                                    RouteMode::Air => "Air",
                                    RouteMode::Express => "Express",
                                }
                            }
                        }
                    }
                }
            }

            div { class: "grid grid-cols-2 gap-3 sm:grid-cols-4",
                div { class: "rounded-lg border border-border bg-surface-subtle p-3",
                    span { class: "text-[11px] font-medium text-foreground-muted", "Great-Circle Distance" }
                    div {
                        "data-shipment-distance": "{km:.0}",
                        class: "mt-1 font-mono text-base font-semibold tabular-nums text-foreground",
                        "{km:.0} km"
                    }
                    span { class: "font-mono text-[11px] text-foreground-subtle",
                        "{nm:.0} nm · {miles:.0} mi"
                    }
                }
                div { class: "rounded-lg border border-border bg-surface-subtle p-3",
                    span { class: "text-[11px] font-medium text-foreground-muted", "Initial Bearing" }
                    div { class: "mt-1 font-mono text-base font-semibold tabular-nums text-foreground",
                        "{bearing:.1}° {compass}"
                    }
                    span { class: "text-[11px] text-foreground-subtle", "Forward azimuth" }
                }
                div { class: "rounded-lg border border-border bg-surface-subtle p-3",
                    span { class: "text-[11px] font-medium text-foreground-muted", "Est. Transit ({mode().label()})" }
                    div { class: "mt-1 font-mono text-base font-semibold tabular-nums text-[var(--dx-accent)]",
                        "{format_transit(transit_hrs)}"
                    }
                    span { class: "text-[11px] text-foreground-subtle", "Includes port/hub handling" }
                }
                div { class: "rounded-lg border border-border bg-surface-subtle p-3",
                    span { class: "text-[11px] font-medium text-foreground-muted", "Est. Freight Quote" }
                    div { class: "mt-1 font-mono text-base font-semibold tabular-nums text-foreground",
                        "${est_usd:.0}"
                    }
                    span { class: "text-[11px] text-foreground-subtle", "Per 1,000 kg / TEU eq." }
                }
            }

            WorldMap::Root {
                projection,
                renderer,
                camera: Some(camera.into()),
                on_camera_change: move |next| camera.set(next),
                routes,
                selected_country,
                on_country_click: move |name: String| {
                    selected_country.set(Some(name));
                },
                WorldMap::Header {
                    WorldMap::Title { "{origin.name} → {destination.name}" }
                    if let Some(info) = selected_info {
                        span { class: "font-mono text-[11px] text-foreground-muted",
                            "Selected: {info}"
                        }
                    } else {
                        span { class: "text-[11px] text-foreground-muted",
                            "Drag to pan/rotate · Scroll to zoom · Click any country"
                        }
                    }
                }
                WorldMap::Canvas { aria_label: "Global shipment route map" }
                WorldMap::Legend {
                    span { class: "inline-flex items-center gap-1.5",
                        span { class: "inline-block h-2.5 w-2.5 rounded-full bg-[var(--secondary-success-color)]" }
                        "Origin: {origin.name}"
                    }
                    span { class: "inline-flex items-center gap-1.5",
                        span { class: "inline-block h-2.5 w-2.5 rounded-full bg-rose-500" }
                        "Destination: {destination.name}"
                    }
                    span { class: "inline-flex items-center gap-1.5",
                        span { class: "inline-block h-0.5 w-4 bg-[var(--dx-accent)]" }
                        "Great-circle arc"
                    }
                }
                WorldMap::Tooltip {}
            }
        }
    }
}
