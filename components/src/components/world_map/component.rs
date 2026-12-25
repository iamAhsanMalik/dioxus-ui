//! WorldMap component powered by [`adoreka_charts`].
//!
//! Re-exports the full [`adoreka_charts::world_map`] compound API (`Root`/`WorldMap`,
//! `Canvas`/`WorldMapCanvas`, `Controls`/`WorldMapControls`, `CountryCard`/`WorldMapCountryCard`,
//! `Legend`/`WorldMapLegend`, `Tooltip`/`WorldMapTooltip`) along with Natural Earth 177-country
//! geometry, SLERP geodesic routes, port presets, and choropleth helpers.

pub use adoreka_charts::core::world_map::{
    build_world_map_scene_full, build_world_map_scene_with_config, compass_direction,
    country_at_lon_lat, country_center, country_index_at_lon_lat, country_meta, country_names,
    distance_km, distance_miles, distance_nautical_miles, estimated_transit_hours, fit_bounds,
    great_circle_arc, infer_continent, initial_bearing_deg, interpolate_camera, iso2_to_flag,
    nearest_country, port_presets, resolve_country_info, unproject_point, ChoroplethScale,
    Continent, CountryGeometry, CountryInfo, CountryLabelConfig, CountryMeta, GeoLocation,
    MapCamera, MapMarker, MapProjection, MapRegion, MapRoute, MapTheme, MarkerStatus,
    PinnedCountryCallout, PlacedCallout, PlacedCountryLabel, ProjectedCountry, ProjectedMarker,
    ProjectedPoint, ProjectedRoute, ProjectedWorldScene, RouteMode, WorldMapConfig, COUNTRIES,
};
pub use adoreka_charts::world_map::{
    use_world_map, Canvas, Canvas as WorldMapCanvas, Controls, Controls as WorldMapControls,
    CountryCard, CountryCard as WorldMapCountryCard, CountryClickEvent, HoveredMapTarget,
    InspectorPlacement, Legend, Legend as WorldMapLegend, MapClickEvent, MapContextMenuEvent,
    MapContextTarget, MarkerClickEvent, Root, Root as WorldMap, Tooltip,
    Tooltip as WorldMapTooltip, WorldMapContext,
};
