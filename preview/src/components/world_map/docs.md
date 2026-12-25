# WorldMap

Powered by [`adoreka-charts`](https://crates.io/crates/adoreka-charts) (`world-map` feature) — 177-country Natural Earth 110m map with interactive 2D Equirectangular & 3D Orthographic Globe projections, SLERP geodesic shipping/flight routes, markers, progressive country labels, and choropleth analytics.

## Quick Start

```rust
use dioxus::prelude::*;
use dioxus_components::world_map::{
    distance_km, port_presets, MapProjection, MapRoute, RouteMode,
};
use dioxus_components::WorldMap;

#[component]
fn FreightMap() -> Element {
    let ports = port_presets();
    let route = MapRoute::new("kl-rtm", ports[0].clone(), ports[3].clone())
        .with_label("Port Klang -> Rotterdam")
        .with_mode(RouteMode::Sea);
    let km = distance_km(
        route.origin.lon,
        route.origin.lat,
        route.destination.lon,
        route.destination.lat,
    );

    rsx! {
        WorldMap::Root {
            initial_projection: MapProjection::Globe,
            routes: vec![route],
            WorldMap::Controls {}
            WorldMap::Canvas { aria_label: format!("Freight lane ({km:.0} km)") }
            WorldMap::Legend {}
            WorldMap::Tooltip {}
            WorldMap::CountryCard {}
        }
    }
}
```
