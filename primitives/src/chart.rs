//! Pure-SVG headless charting primitive (`Chart::Root`, `Header`, `Title`, `Canvas`, `Legend`,
//! `Tooltip`) supporting Line, Bar, Area, Pie, and Candlestick visualizations with zero
//! `document::eval`.

use crate::data_flag;
use dioxus_core::prelude::*;

/// Visualization type rendered by [`Canvas`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartKind {
    /// Connected line chart.
    #[default]
    Line,
    /// Vertical bar chart.
    Bar,
    /// Filled area chart beneath a line.
    Area,
    /// Proportional pie/donut chart.
    Pie,
    /// OHLC financial candlestick chart.
    Candlestick,
}

impl ChartKind {
    /// Returns the `data-kind` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Bar => "bar",
            Self::Area => "area",
            Self::Pie => "pie",
            Self::Candlestick => "candlestick",
        }
    }
}

/// Single labeled numeric datum for Line, Bar, Area, and Pie charts.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartPoint {
    /// X-axis or slice label.
    pub label: String,
    /// Numeric Y or slice value.
    pub value: f64,
}

impl ChartPoint {
    /// Creates a new [`ChartPoint`].
    pub fn new(label: impl Into<String>, value: f64) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}

/// OHLC datum for [`ChartKind::Candlestick`].
#[derive(Debug, Clone, PartialEq)]
pub struct CandlePoint {
    /// Period label (e.g., date or ticker interval).
    pub label: String,
    /// Opening price.
    pub open: f64,
    /// Period high price.
    pub high: f64,
    /// Period low price.
    pub low: f64,
    /// Closing price.
    pub close: f64,
}

impl CandlePoint {
    /// Creates a new [`CandlePoint`].
    pub fn new(label: impl Into<String>, open: f64, high: f64, low: f64, close: f64) -> Self {
        Self {
            label: label.into(),
            open,
            high,
            low,
            close,
        }
    }
}

/// Named data series rendered by [`Canvas`].
#[derive(Debug, Clone, PartialEq)]
pub struct ChartSeries {
    /// Series display name.
    pub name: String,
    /// Ordered data points.
    pub points: Vec<ChartPoint>,
    /// Optional CSS stroke/fill color.
    pub color: Option<String>,
}

impl ChartSeries {
    /// Creates a new [`ChartSeries`].
    pub fn new(name: impl Into<String>, points: Vec<ChartPoint>) -> Self {
        Self {
            name: name.into(),
            points,
            color: None,
        }
    }

    /// Sets an explicit CSS color for this series.
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// Active hovered or selected datum exposed to [`Tooltip`].
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveDatum {
    /// Series name.
    pub series: String,
    /// Point label.
    pub label: String,
    /// Formatted numeric value.
    pub value: String,
}

/// Computes `(min, max)` Y-axis bounds across series with safe non-zero span.
pub fn normalize_bounds(values: &[f64]) -> (f64, f64) {
    let mut min_v = f64::INFINITY;
    let mut max_v = f64::NEG_INFINITY;
    for &v in values {
        if v.is_finite() {
            min_v = min_v.min(v);
            max_v = max_v.max(v);
        }
    }
    if !min_v.is_finite() || !max_v.is_finite() {
        return (0.0, 1.0);
    }
    if (max_v - min_v).abs() < f64::EPSILON {
        (min_v.min(0.0), (max_v + 1.0).max(1.0))
    } else {
        (min_v.min(0.0), max_v)
    }
}

/// Builds an SVG `<path>` `d` attribute for a pie slice centered at `(cx, cy)`.
pub fn pie_arc_path(cx: f64, cy: f64, radius: f64, start_rad: f64, end_rad: f64) -> String {
    let x1 = cx + radius * start_rad.cos();
    let y1 = cy + radius * start_rad.sin();
    let x2 = cx + radius * end_rad.cos();
    let y2 = cy + radius * end_rad.sin();
    let large_arc = if (end_rad - start_rad) > std::f64::consts::PI {
        1
    } else {
        0
    };
    format!("M {cx:.2} {cy:.2} L {x1:.2} {y1:.2} A {radius:.2} {radius:.2} 0 {large_arc} 1 {x2:.2} {y2:.2} Z")
}

const DEFAULT_PALETTE: &[&str] = &[
    "#3b82f6", "#10b981", "#f59e0b", "#ef4444", "#8b5cf6", "#06b6d4",
];

#[derive(Clone, Copy)]
struct ChartContext {
    kind: ReadSignal<ChartKind>,
    series: ReadSignal<Vec<ChartSeries>>,
    candles: ReadSignal<Vec<CandlePoint>>,
    active: Signal<Option<ActiveDatum>>,
    width: f64,
    height: f64,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Visualization type (`Line`, `Bar`, `Area`, `Pie`, `Candlestick`).
    #[props(default)]
    pub kind: ReadSignal<ChartKind>,

    /// Data series for Line, Bar, Area, and Pie charts.
    #[props(default)]
    pub series: ReadSignal<Vec<ChartSeries>>,

    /// OHLC candle points for [`ChartKind::Candlestick`].
    #[props(default)]
    pub candles: ReadSignal<Vec<CandlePoint>>,

    /// SVG viewBox width. Defaults to `600.0`.
    #[props(default = 600.0)]
    pub width: f64,

    /// SVG viewBox height. Defaults to `260.0`.
    #[props(default = 260.0)]
    pub height: f64,

    /// Accessible label for the chart figure.
    #[props(default = "Data chart".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the root `<figure>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Chart subcomponents (`Header`, `Canvas`, `Legend`, `Tooltip`).
    pub children: Element,
}

/// Root chart figure container providing reactive chart data and active datum state.
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Chart;
///
/// #[component]
/// fn Demo() -> Element {
///     let series = vec![Chart::ChartSeries::new(
///         "Requests",
///         vec![
///             Chart::ChartPoint::new("Mon", 120.0),
///             Chart::ChartPoint::new("Tue", 180.0),
///             Chart::ChartPoint::new("Wed", 150.0),
///         ],
///     )];
///     rsx! {
///         Chart::Root {
///             kind: Chart::ChartKind::Line,
///             series,
///             Chart::Header { Chart::Title { "Traffic" } }
///             Chart::Canvas {}
///             Chart::Legend {}
///             Chart::Tooltip {}
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let active = use_signal(|| None::<ActiveDatum>);
    use_context_provider(|| ChartContext {
        kind: props.kind,
        series: props.series,
        candles: props.candles,
        active,
        width: props.width.max(120.0),
        height: props.height.max(80.0),
    });

    let kind = (props.kind)();
    rsx! {
        figure {
            "aria-label": "{props.aria_label}",
            "data-chart-root": "",
            "data-kind": kind.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes applied to the header container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Header contents.
    pub children: Element,
}

/// Header container above [`Canvas`].
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! {
        div {
            "data-chart-header": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes applied to the `<figcaption>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Chart title text.
    pub children: Element,
}

/// Semantic `<figcaption>` title for the chart.
#[component]
pub fn Title(props: TitleProps) -> Element {
    rsx! {
        figcaption {
            "data-chart-title": "",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Canvas`].
#[derive(Props, Clone, PartialEq)]
pub struct CanvasProps {
    /// Accessible label for the `<svg>` graphic.
    #[props(default = "Chart graphic".to_string())]
    pub aria_label: String,

    /// Additional HTML attributes applied to the `<svg>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Pure-SVG chart canvas rendering Line, Bar, Area, Pie, or Candlestick geometry.
#[component]
pub fn Canvas(props: CanvasProps) -> Element {
    let mut ctx: ChartContext = use_context();
    let kind = (ctx.kind)();
    let series = (ctx.series)();
    let candles = (ctx.candles)();
    let w = ctx.width;
    let h = ctx.height;
    let pad_l = 40.0;
    let pad_r = 16.0;
    let pad_t = 16.0;
    let pad_b = 28.0;
    let plot_w = (w - pad_l - pad_r).max(10.0);
    let plot_h = (h - pad_t - pad_b).max(10.0);
    let view_box = format!("0 0 {w:.0} {h:.0}");

    let mut all_vals = Vec::new();
    for s in &series {
        for p in &s.points {
            all_vals.push(p.value);
        }
    }
    for c in &candles {
        all_vals.push(c.low);
        all_vals.push(c.high);
    }
    let (min_v, max_v) = normalize_bounds(&all_vals);
    let span = (max_v - min_v).max(f64::EPSILON);
    let map_y = |v: f64| pad_t + plot_h * (1.0 - ((v - min_v) / span));

    rsx! {
        svg {
            role: "img",
            "aria-label": "{props.aria_label}",
            view_box: "{view_box}",
            "data-chart-canvas": "",
            "data-kind": kind.as_str(),
            ..props.attributes,
            if kind != ChartKind::Pie {
                for step in 0..=4 {
                    {
                        let gy = pad_t + (plot_h * (step as f64) / 4.0);
                        rsx! {
                            line {
                                key: "grid-{step}",
                                x1: "{pad_l:.1}",
                                y1: "{gy:.1}",
                                x2: "{w - pad_r:.1}",
                                y2: "{gy:.1}",
                                stroke: "currentColor",
                                stroke_opacity: "0.12",
                                stroke_width: "1",
                            }
                        }
                    }
                }
            }
            match kind {
                ChartKind::Line | ChartKind::Area => rsx! {
                    for (si, s) in series.iter().enumerate() {
                        {
                            let color = s.color.clone().unwrap_or_else(|| DEFAULT_PALETTE[si % DEFAULT_PALETTE.len()].to_string());
                            let n = s.points.len().max(1);
                            let coords: Vec<(f64, f64, String, f64)> = s.points.iter().enumerate().map(|(i, p)| {
                                let x = if n == 1 {
                                    pad_l + plot_w / 2.0
                                } else {
                                    pad_l + (plot_w * (i as f64) / ((n - 1) as f64))
                                };
                                (x, map_y(p.value), p.label.clone(), p.value)
                            }).collect();
                            let poly = coords.iter().map(|(x, y, _, _)| format!("{x:.1},{y:.1}")).collect::<Vec<_>>().join(" ");
                            let area_path = if let (Some(first), Some(last)) = (coords.first(), coords.last()) {
                                let base_y = pad_t + plot_h;
                                let mut d = format!("M {:.1} {:.1} ", first.0, base_y);
                                for (x, y, _, _) in &coords {
                                    d.push_str(&format!("L {x:.1} {y:.1} "));
                                }
                                d.push_str(&format!("L {:.1} {:.1} Z", last.0, base_y));
                                d
                            } else {
                                String::new()
                            };
                            let sname = s.name.clone();
                            rsx! {
                                g { key: "series-{si}", "data-chart-series": "{sname}",
                                    if kind == ChartKind::Area && !area_path.is_empty() {
                                        path {
                                            d: "{area_path}",
                                            fill: "{color}",
                                            fill_opacity: "0.2",
                                        }
                                    }
                                    polyline {
                                        fill: "none",
                                        stroke: "{color}",
                                        stroke_width: "2",
                                        points: "{poly}",
                                    }
                                    for (pi, (x, y, label, val)) in coords.into_iter().enumerate() {
                                        {
                                            let sn = sname.clone();
                                            let lb = label.clone();
                                            let vs = format!("{val:.1}");
                                            rsx! {
                                                circle {
                                                    key: "pt-{si}-{pi}",
                                                    cx: "{x:.1}",
                                                    cy: "{y:.1}",
                                                    r: "4",
                                                    fill: "{color}",
                                                    "data-chart-point": "{lb}",
                                                    onclick: move |_| {
                                                        ctx.active.set(Some(ActiveDatum {
                                                            series: sn.clone(),
                                                            label: lb.clone(),
                                                            value: vs.clone(),
                                                        }));
                                                    },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                ChartKind::Bar => rsx! {
                    if let Some(first) = series.first() {
                        {
                            let s_count = series.len().max(1) as f64;
                            let p_count = first.points.len().max(1) as f64;
                            let group_w = plot_w / p_count;
                            let bar_w = (group_w * 0.72 / s_count).max(4.0);
                            let base_y = pad_t + plot_h;
                            rsx! {
                                for (si, s) in series.iter().enumerate() {
                                    {
                                        let color = s.color.clone().unwrap_or_else(|| DEFAULT_PALETTE[si % DEFAULT_PALETTE.len()].to_string());
                                        let sname = s.name.clone();
                                        rsx! {
                                            for (pi, p) in s.points.iter().enumerate() {
                                                {
                                                    let x = pad_l + (pi as f64) * group_w + group_w * 0.14 + (si as f64) * bar_w;
                                                    let y = map_y(p.value);
                                                    let bh = (base_y - y).max(1.0);
                                                    let sn = sname.clone();
                                                    let lb = p.label.clone();
                                                    let vs = format!("{:.1}", p.value);
                                                    rsx! {
                                                        rect {
                                                            key: "bar-{si}-{pi}",
                                                            x: "{x:.1}",
                                                            y: "{y:.1}",
                                                            width: "{bar_w:.1}",
                                                            height: "{bh:.1}",
                                                            rx: "2",
                                                            fill: "{color}",
                                                            "data-chart-bar": "{lb}",
                                                            onclick: move |_| {
                                                                ctx.active.set(Some(ActiveDatum {
                                                                    series: sn.clone(),
                                                                    label: lb.clone(),
                                                                    value: vs.clone(),
                                                                }));
                                                            },
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                ChartKind::Pie => rsx! {
                    if let Some(first) = series.first() {
                        {
                            let total: f64 = first.points.iter().map(|p| p.value.max(0.0)).sum::<f64>().max(f64::EPSILON);
                            let cx = w / 2.0;
                            let cy = h / 2.0;
                            let radius = (w.min(h) * 0.38).max(20.0);
                            let mut angle = -std::f64::consts::FRAC_PI_2;
                            let slices: Vec<(String, String, String, f64)> = first.points.iter().enumerate().map(|(i, p)| {
                                let sweep = (p.value.max(0.0) / total) * std::f64::consts::TAU;
                                let d = pie_arc_path(cx, cy, radius, angle, angle + sweep);
                                angle += sweep;
                                let color = DEFAULT_PALETTE[i % DEFAULT_PALETTE.len()].to_string();
                                (d, color, p.label.clone(), p.value)
                            }).collect();
                            let sname = first.name.clone();
                            rsx! {
                                for (i, (d, color, lb, val)) in slices.into_iter().enumerate() {
                                    {
                                        let sn = sname.clone();
                                        let label_click = lb.clone();
                                        let vs = format!("{val:.1}");
                                        rsx! {
                                            path {
                                                key: "slice-{i}",
                                                d: "{d}",
                                                fill: "{color}",
                                                "data-chart-slice": "{lb}",
                                                onclick: move |_| {
                                                    ctx.active.set(Some(ActiveDatum {
                                                        series: sn.clone(),
                                                        label: label_click.clone(),
                                                        value: vs.clone(),
                                                    }));
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                ChartKind::Candlestick => rsx! {
                    {
                        let count = candles.len().max(1) as f64;
                        let slot_w = plot_w / count;
                        let body_w = (slot_w * 0.5).clamp(4.0, 20.0);
                        rsx! {
                            for (ci, c) in candles.iter().enumerate() {
                                {
                                    let cx = pad_l + (ci as f64 + 0.5) * slot_w;
                                    let y_high = map_y(c.high);
                                    let y_low = map_y(c.low);
                                    let y_open = map_y(c.open);
                                    let y_close = map_y(c.close);
                                    let body_top = y_open.min(y_close);
                                    let body_h = (y_open - y_close).abs().max(2.0);
                                    let up = c.close >= c.open;
                                    let color = if up { "#10b981" } else { "#ef4444" };
                                    let lb = c.label.clone();
                                    let vs = format!("O:{:.1} H:{:.1} L:{:.1} C:{:.1}", c.open, c.high, c.low, c.close);
                                    rsx! {
                                        g {
                                            key: "candle-{ci}",
                                            "data-chart-candle": "{lb}",
                                            "data-bullish": data_flag(up),
                                            onclick: move |_| {
                                                ctx.active.set(Some(ActiveDatum {
                                                    series: "OHLC".to_string(),
                                                    label: lb.clone(),
                                                    value: vs.clone(),
                                                }));
                                            },
                                            line {
                                                x1: "{cx:.1}",
                                                y1: "{y_high:.1}",
                                                x2: "{cx:.1}",
                                                y2: "{y_low:.1}",
                                                stroke: "{color}",
                                                stroke_width: "1.5",
                                            }
                                            rect {
                                                x: "{cx - body_w / 2.0:.1}",
                                                y: "{body_top:.1}",
                                                width: "{body_w:.1}",
                                                height: "{body_h:.1}",
                                                fill: "{color}",
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}

/// Props for [`Legend`].
#[derive(Props, Clone, PartialEq)]
pub struct LegendProps {
    /// Additional HTML attributes applied to the legend list.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Series legend automatically populated from [`Root`] series.
#[component]
pub fn Legend(props: LegendProps) -> Element {
    let ctx: ChartContext = use_context();
    let series = (ctx.series)();

    rsx! {
        div {
            role: "list",
            aria_label: "Chart legend",
            "data-chart-legend": "",
            ..props.attributes,
            for (idx, s) in series.iter().enumerate() {
                {
                    let color = s
                        .color
                        .clone()
                        .unwrap_or_else(|| DEFAULT_PALETTE[idx % DEFAULT_PALETTE.len()].to_string());
                    let swatch_style = format!("background: {color};");
                    rsx! {
                        div {
                            key: "legend-{idx}",
                            role: "listitem",
                            "data-chart-legend-item": "",
                            span {
                                aria_hidden: "true",
                                "data-chart-swatch": "",
                                style: "{swatch_style}",
                            }
                            span { "{s.name}" }
                        }
                    }
                }
            }
        }
    }
}

/// Props for [`Tooltip`].
#[derive(Props, Clone, PartialEq)]
pub struct TooltipProps {
    /// Additional HTML attributes applied to the tooltip readout.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Live readout displaying the currently selected/active datum (`role="status"`).
#[component]
pub fn Tooltip(props: TooltipProps) -> Element {
    let ctx: ChartContext = use_context();
    let active = (ctx.active)();

    rsx! {
        div {
            role: "status",
            aria_live: "polite",
            "data-chart-tooltip": "",
            "data-active": data_flag(active.is_some()),
            ..props.attributes,
            if let Some(ref datum) = active {
                "{datum.series} — {datum.label}: {datum.value}"
            } else {
                "Select a data point to inspect"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{normalize_bounds, pie_arc_path};

    #[test]
    fn bounds_and_pie_geometry_are_valid() {
        assert_eq!(normalize_bounds(&[10.0, 40.0, 25.0]), (0.0, 40.0));
        assert_eq!(normalize_bounds(&[]), (0.0, 1.0));
        let path = pie_arc_path(100.0, 100.0, 50.0, 0.0, std::f64::consts::FRAC_PI_2);
        assert!(path.starts_with("M 100.00 100.00"));
        assert!(path.ends_with(" Z"));
    }
}
