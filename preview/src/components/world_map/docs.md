WorldMap is a pure-Rust, zero-`document::eval` interactive geographic visualization component supporting Flat (Equirectangular) and 3D Orthographic Globe projections, dual SVG + HTML5 Canvas rendering (with automatic SVG fallback on Blitz/Desktop/SSR), choropleth country shading, great-circle geodesic routes, and Haversine distance/bearing math for logistics and shipment applications.

> Bundled with 177 public-domain Natural Earth (1:110m) country boundaries — zero API keys, zero external map tiles, and automatically synced with Light/Dark mode and accent color presets.

## Import

Install via the CLI (`dx components add world_map`) and import the compound namespace:

```rust
use dioxus::prelude::*;
use dioxus_components::WorldMap;
use dioxus_components::world_map::{
    distance_km, distance_nautical_miles, estimated_transit_hours, initial_bearing_deg,
    GeoLocation, MapRoute, RouteMode, WorldMapProjection, WorldMapRenderer,
};
```

## Component Structure

```rust
let origin = GeoLocation::new("Port Klang (MY)", 3.0005, 101.3928);
let destination = GeoLocation::new("Rotterdam (NL)", 51.9244, 4.4777);
let km = distance_km(&origin, &destination);

WorldMap::Root {
    projection: WorldMapProjection::Flat,
    renderer: WorldMapRenderer::Auto,
    routes: vec![MapRoute::new("lane-1", "KL -> Rotterdam", origin, destination)],
    WorldMap::Header {
        WorldMap::Title { "Active Freight Lane ({km:.0} km)" }
    }
    WorldMap::Canvas { aria_label: "Shipment route map" }
    WorldMap::Legend { /* origin / destination markers */ }
    WorldMap::Tooltip {}
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `WorldMap::Root` | `WorldMap::RootProps` | State container for projection, renderer, camera, routes, and choropleth metrics. |
| `WorldMap::Header` | `WorldMap::HeaderProps` | Header bar aligning title and selected country or route metadata. |
| `WorldMap::Title` | `WorldMap::TitleProps` | Semantic `<figcaption>` title for the map figure. |
| `WorldMap::Canvas` | `WorldMap::CanvasProps` | Interactive `<svg>` or `<canvas>` map surface with drag pan/rotate, wheel zoom, and keyboard controls. |
| `WorldMap::Legend` | `WorldMap::LegendProps` | Legend container below the map surface. |
| `WorldMap::Tooltip` | `WorldMap::TooltipProps` | Live hover badge showing hovered country name and metric value. |

## Props & API Reference

### `WorldMap::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `projection` | `ReadSignal<WorldMapProjection>` | `Flat` | Map projection (`Flat` Equirectangular or `Globe` 3D Orthographic). |
| `renderer` | `ReadSignal<WorldMapRenderer>` | `Svg` | Rendering backend (`Svg`, `Canvas`, or `Auto`; falls back to SVG on Blitz/Desktop). |
| `default_camera` | `MapCamera` | `lon: 20, lat: 16, zoom: 1.0` | Initial camera center and zoom level. |
| `camera` | `Option<ReadSignal<MapCamera>>` | `None` | Optional controlled camera signal. |
| `routes` | `ReadSignal<Vec<MapRoute>>` | `vec![]` | Great-circle arcs with origin/destination markers. |
| `country_values` | `ReadSignal<HashMap<String, f64>>` | `{}` | Choropleth values keyed by Natural Earth country name. |
| `selected_country` | `ReadSignal<Option<String>>` | `None` | Highlighted country name. |
| `colors` | `ReadSignal<WorldMapColors>` | Theme tokens | Theme-aware ocean, land, border, graticule, route, and marker colors. |
| `show_graticule` | `bool` | `true` | Render latitude/longitude gridlines. |
| `show_borders` | `bool` | `true` | Render country border strokes. |
| `interactive` | `bool` | `true` | Enable drag pan/rotate, wheel zoom, and arrow-key navigation. |
| `on_country_click` | `Option<EventHandler<String>>` | `None` | Fired when a user clicks a country polygon. |
| `on_camera_change` | `Option<EventHandler<MapCamera>>` | `None` | Fired whenever camera center or zoom updates. |

### Geodesic & Logistics Helpers

| Function | Returns | Description |
| :--- | :--- | :--- |
| `distance_km(&a, &b)` | `f64` | Great-circle Haversine distance in kilometers (`R = 6371.0088 km`). |
| `distance_nautical_miles(&a, &b)` | `f64` | Great-circle distance in nautical miles (aviation/maritime). |
| `distance_miles(&a, &b)` | `f64` | Great-circle distance in statute miles. |
| `initial_bearing_deg(&a, &b)` | `f64` | Initial forward compass azimuth (`0.0..360.0°`). |
| `compass_direction(deg)` | `&'static str` | 8-point compass direction (`N`, `NE`, `E`, ...). |
| `estimated_transit_hours(km, mode)` | `f64` | Realistic transit estimate for `RouteMode::Sea`, `Air`, or `Express`. |
| `great_circle_points(&a, &b, steps)` | `Vec<(f64, f64)>` | Unit-sphere SLERP coordinates for smooth curved route arcs. |
| `port_presets()` | `Vec<GeoLocation>` | 12 global logistics & shipping hubs. |
| `country_names()` / `country_center(name)` | `Vec<&str>` / `Option<GeoLocation>` | Country list and approximate centroid lookup. |

## Included Examples

- **Main (`Shipment & Freight Route Calculator`)**: Select origin and destination ports, swap lanes, toggle `Sea` / `Air` / `Express`, switch `Flat` vs `Globe` and `SVG` vs `Canvas`, and inspect live great-circle distance (`km` / `nm` / `mi`), bearing, transit time, and freight estimate.
- **Choropleth (`Regional Shipment Volume`)**: Shades countries proportionally by active monthly container volume (`TEU`) with interactive country selection across Globe and Flat projections.

## Accessibility & Keyboard

- Semantic `<figure>` + `<figcaption>` structure with `role="img"` and `aria-label` on the map surface.
- Keyboard controls when focused: `ArrowLeft` / `ArrowRight` / `ArrowUp` / `ArrowDown` pan/rotate, `+` / `-` zoom, `Home` resets camera.
