use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_components::WorldMap;
use dioxus_components::world_map::{WorldMapProjection, WorldMapRenderer};

fn shipment_volumes() -> HashMap<String, f64> {
    HashMap::from([
        ("United States of America".into(), 1420.0),
        ("China".into(), 1680.0),
        ("Germany".into(), 980.0),
        ("United Kingdom".into(), 840.0),
        ("Malaysia".into(), 760.0),
        ("Japan".into(), 910.0),
        ("Australia".into(), 520.0),
        ("Brazil".into(), 430.0),
        ("India".into(), 1120.0),
        ("France".into(), 670.0),
        ("Canada".into(), 590.0),
        ("Netherlands".into(), 880.0),
        ("United Arab Emirates".into(), 790.0),
        ("Pakistan".into(), 490.0),
        ("South Korea".into(), 740.0),
    ])
}

fn pill_cls(active: bool) -> &'static str {
    if active {
        "rounded-md border border-border-strong bg-surface px-2.5 py-1 text-xs font-semibold text-foreground shadow-xs"
    } else {
        "rounded-md border border-transparent px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground"
    }
}

#[component]
pub fn Demo() -> Element {
    let volumes = use_hook(shipment_volumes);
    let mut selected = use_signal(|| Some("Malaysia".to_string()));
    let mut projection = use_signal(|| WorldMapProjection::Globe);
    let mut renderer = use_signal(|| WorldMapRenderer::Svg);

    let active_vol = selected()
        .as_ref()
        .and_then(|c| volumes.get(c).copied())
        .unwrap_or(0.0);

    rsx! {
        div { class: "flex w-full max-w-5xl flex-col gap-4 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex flex-wrap items-center justify-between gap-2.5",
                div {
                    h3 { class: "m-0 text-sm font-semibold text-foreground",
                        "Regional Shipment Volume Choropleth"
                    }
                    p { class: "mt-0.5 mb-0 text-xs text-foreground-muted",
                        "Shades countries proportionally by active monthly shipments. Click any highlighted market to inspect."
                    }
                }
                div { class: "flex items-center gap-2",
                    div { class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                        button {
                            r#type: "button",
                            class: pill_cls(projection() == WorldMapProjection::Globe),
                            onclick: move |_| projection.set(WorldMapProjection::Globe),
                            "Globe"
                        }
                        button {
                            r#type: "button",
                            class: pill_cls(projection() == WorldMapProjection::Flat),
                            onclick: move |_| projection.set(WorldMapProjection::Flat),
                            "Flat"
                        }
                    }
                    div { class: "inline-flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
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
                }
            }

            WorldMap::Root {
                projection,
                renderer,
                country_values: volumes.clone(),
                selected_country: selected,
                on_country_click: move |c: String| selected.set(Some(c)),
                WorldMap::Header {
                    WorldMap::Title { "Active Monthly Containers (TEU)" }
                    if let Some(country) = selected() {
                        span { class: "font-mono text-xs font-semibold text-[var(--dx-accent)]",
                            "{country}: {active_vol:.0} TEU"
                        }
                    }
                }
                WorldMap::Canvas { aria_label: "Global shipment volume choropleth map" }
                WorldMap::Tooltip {}
            }
        }
    }
}
