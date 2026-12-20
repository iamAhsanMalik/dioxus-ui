use dioxus::prelude::*;
pub use dioxus_primitives::WorldMap::{
    compass_direction, country_center, country_names, distance_km, distance_miles,
    distance_nautical_miles, estimated_transit_hours, great_circle_points, initial_bearing_deg,
    port_presets, CountryGeometry, GeoLocation, MapCamera, MapRoute, RouteMode, WorldMapColors,
    WorldMapContext, WorldMapProjection, WorldMapRenderer, COUNTRIES,
};
use dioxus_primitives::{
    dioxus_attributes::attributes, merge_attributes, WorldMap as WorldMapPrimitive,
};

#[css_module("/src/components/world_map/style.css")]
pub struct Styles;

#[component]
pub fn WorldMap(mut props: WorldMapPrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(figure {
            class: Styles::dx_world_map
        }),
        props.attributes,
    ]);
    WorldMapPrimitive::Root(props)
}

#[component]
pub fn WorldMapHeader(mut props: WorldMapPrimitive::HeaderProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_world_map_header
        }),
        props.attributes,
    ]);
    WorldMapPrimitive::Header(props)
}

#[component]
pub fn WorldMapTitle(mut props: WorldMapPrimitive::TitleProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(figcaption {
            class: Styles::dx_world_map_title
        }),
        props.attributes,
    ]);
    WorldMapPrimitive::Title(props)
}

#[component]
pub fn WorldMapCanvas(mut props: WorldMapPrimitive::CanvasProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(svg {
            class: Styles::dx_world_map_canvas
        }),
        props.attributes,
    ]);
    WorldMapPrimitive::Canvas(props)
}

#[component]
pub fn WorldMapLegend(mut props: WorldMapPrimitive::LegendProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_world_map_legend
        }),
        props.attributes,
    ]);
    WorldMapPrimitive::Legend(props)
}

#[component]
pub fn WorldMapTooltip(mut props: WorldMapPrimitive::TooltipProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_world_map_tooltip
        }),
        props.attributes,
    ]);
    WorldMapPrimitive::Tooltip(props)
}
