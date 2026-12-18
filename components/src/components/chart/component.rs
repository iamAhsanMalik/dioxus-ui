use dioxus::prelude::*;
pub use dioxus_primitives::Chart::{
    donut_arc_path, format_tick, line_path, lttb_downsample, nearest_point_index, nice_ticks,
    ActiveDatum, CandlePoint, ChartKind, ChartPoint, ChartRenderer, ChartSeries,
};
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes, Chart as ChartPrimitive};

#[css_module("/src/components/chart/style.css")]
pub struct Styles;

#[component]
pub fn Chart(mut props: ChartPrimitive::RootProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(figure {
            class: Styles::dx_chart
        }),
        props.attributes,
    ]);
    ChartPrimitive::Root(props)
}

#[component]
pub fn ChartHeader(mut props: ChartPrimitive::HeaderProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_chart_header
        }),
        props.attributes,
    ]);
    ChartPrimitive::Header(props)
}

#[component]
pub fn ChartTitle(mut props: ChartPrimitive::TitleProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(figcaption {
            class: Styles::dx_chart_title
        }),
        props.attributes,
    ]);
    ChartPrimitive::Title(props)
}

#[component]
pub fn ChartCanvas(mut props: ChartPrimitive::CanvasProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(svg {
            class: Styles::dx_chart_canvas
        }),
        props.attributes,
    ]);
    ChartPrimitive::Canvas(props)
}

#[component]
pub fn ChartLegend(mut props: ChartPrimitive::LegendProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_chart_legend
        }),
        props.attributes,
    ]);
    ChartPrimitive::Legend(props)
}

#[component]
pub fn ChartTooltip(mut props: ChartPrimitive::TooltipProps) -> Element {
    props.attributes = merge_attributes(vec![
        attributes!(div {
            class: Styles::dx_chart_tooltip
        }),
        props.attributes,
    ]);
    ChartPrimitive::Tooltip(props)
}
