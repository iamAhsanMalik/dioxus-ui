//! High-quality headless charting primitive (`Chart::Root`, `Header`, `Title`, `Canvas`,
//! `Legend`, `Tooltip`) supporting Line, Bar, StackedBar, Area, Pie/Donut, Scatter,
//! Sparkline, and Candlestick visualizations with hybrid SVG + HiDPI HTML5 `<canvas>`
//! rendering, LTTB downsampling, smooth curves, nice axis ticks, interactive legend
//! toggling, crosshair hover, and zero `document::eval`.

use std::collections::BTreeSet;

use crate::data_flag;
use dioxus_core::prelude::*;

/// Visualization type rendered by [`Canvas`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartKind {
    /// Connected line chart (supports `smooth` cubic Bezier curves).
    #[default]
    Line,
    /// Vertical bar chart.
    Bar,
    /// Multi-series stacked vertical bar chart.
    StackedBar,
    /// Filled area chart beneath a line (with soft vertical gradient).
    Area,
    /// Proportional pie or donut chart (`inner_radius > 0.0`).
    Pie,
    /// Scatter plot rendered as discrete markers.
    Scatter,
    /// Compact inline sparkline without axes, grid, or legend chrome.
    Sparkline,
    /// OHLC financial candlestick chart.
    Candlestick,
}

impl ChartKind {
    /// Returns the `data-kind` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Bar => "bar",
            Self::StackedBar => "stacked-bar",
            Self::Area => "area",
            Self::Pie => "pie",
            Self::Scatter => "scatter",
            Self::Sparkline => "sparkline",
            Self::Candlestick => "candlestick",
        }
    }
}

/// Rendering backend selected by [`Root`] / [`Canvas`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChartRenderer {
    /// Crisp vector SVG with full SSR output and DOM/ARIA interactivity.
    #[default]
    Svg,
    /// High-speed HTML5 `<canvas>` rendered via typed `web_sys` (zero `document::eval`).
    Canvas,
    /// Uses `Svg` below `canvas_threshold` points and switches to `Canvas` above it.
    Auto,
}

impl ChartRenderer {
    /// Returns the `data-renderer` attribute string.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::Canvas => "canvas",
            Self::Auto => "auto",
        }
    }

    /// Resolves whether to use `<canvas>` given `point_count` and `threshold`.
    pub fn should_use_canvas(self, point_count: usize, threshold: usize) -> bool {
        match self {
            Self::Svg => false,
            Self::Canvas => true,
            Self::Auto => point_count > threshold,
        }
    }
}

/// Single labeled numeric datum for Line, Bar, StackedBar, Area, Pie, Scatter, and Sparkline charts.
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
    /// Optional X coordinate in viewBox space for crosshair rendering.
    pub crosshair_x: Option<f64>,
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

/// Computes human-readable "nice" Y-axis tick values covering `[min_v, max_v]`.
pub fn nice_ticks(min_v: f64, max_v: f64, target_count: usize) -> Vec<f64> {
    let count = target_count.max(2) as f64;
    let span = (max_v - min_v).abs();
    if !span.is_finite() || span <= f64::EPSILON {
        return vec![0.0, 1.0];
    }
    let raw_step = span / (count - 1.0);
    let mag = 10f64.powf(raw_step.log10().floor());
    let norm = raw_step / mag;
    let nice_norm = if norm <= 1.0 {
        1.0
    } else if norm <= 2.0 {
        2.0
    } else if norm <= 2.5 {
        2.5
    } else if norm <= 5.0 {
        5.0
    } else {
        10.0
    };
    let step = nice_norm * mag;
    let nice_min = (min_v / step).floor() * step;
    let nice_max = (max_v / step).ceil() * step;

    let mut ticks = Vec::new();
    let mut val = nice_min;
    let mut guard = 0usize;
    while val <= nice_max + step * 0.001 && guard < 32 {
        ticks.push(if val.abs() < 1e-12 { 0.0 } else { val });
        val += step;
        guard += 1;
    }
    if ticks.len() < 2 {
        ticks.push(nice_min + step);
    }
    ticks
}

/// Formats a numeric axis tick compactly (`0`, `25`, `1.2k`, `3.4M`).
pub fn format_tick(val: f64) -> String {
    let abs = val.abs();
    if abs >= 1_000_000.0 {
        format!("{:.1}M", val / 1_000_000.0)
    } else if abs >= 1_000.0 {
        format!("{:.1}k", val / 1_000.0)
    } else if (val.fract()).abs() < 1e-6 {
        format!("{val:.0}")
    } else {
        format!("{val:.1}")
    }
}

/// Largest-Triangle-Three-Buckets (LTTB) downsampling preserving visual peaks and valleys.
pub fn lttb_downsample(points: &[ChartPoint], threshold: usize) -> Vec<ChartPoint> {
    let len = points.len();
    if threshold >= len || threshold < 3 {
        return points.to_vec();
    }
    let mut sampled = Vec::with_capacity(threshold);
    sampled.push(points[0].clone());

    let bucket_size = (len - 2) as f64 / (threshold - 2) as f64;
    let mut a = 0usize;

    for i in 0..(threshold - 2) {
        let range_start = ((((i + 1) as f64) * bucket_size).floor() as usize + 1).min(len);
        let range_end = ((((i + 2) as f64) * bucket_size).floor() as usize + 1).min(len);
        let avg_count = range_end.saturating_sub(range_start).max(1) as f64;
        let mut avg_x = 0.0;
        let mut avg_y = 0.0;
        for (j, pt) in points[range_start..range_end].iter().enumerate() {
            let v = if pt.value.is_finite() { pt.value } else { 0.0 };
            avg_x += (range_start + j) as f64;
            avg_y += v;
        }
        avg_x /= avg_count;
        avg_y /= avg_count;

        let bucket_start = (((i as f64) * bucket_size).floor() as usize + 1).min(len);
        let bucket_end = ((((i + 1) as f64) * bucket_size).floor() as usize + 1).min(len);
        let ax = a as f64;
        let ay = if points[a].value.is_finite() {
            points[a].value
        } else {
            0.0
        };

        let mut max_area = -1.0;
        let mut next_a = bucket_start.min(len.saturating_sub(1));
        for (offset, pt) in points[bucket_start..bucket_end].iter().enumerate() {
            let by = if pt.value.is_finite() { pt.value } else { 0.0 };
            let bx = (bucket_start + offset) as f64;
            let area = ((ax - avg_x) * (by - ay) - (ax - bx) * (avg_y - ay)).abs() * 0.5;
            if area > max_area {
                max_area = area;
                next_a = bucket_start + offset;
            }
        }
        sampled.push(points[next_a].clone());
        a = next_a;
    }

    sampled.push(points[len - 1].clone());
    sampled
}

/// Builds a smooth cubic Bezier SVG path `d` attribute (or straight segments if `smooth == false`).
pub fn line_path(coords: &[(f64, f64)], smooth: bool) -> String {
    let finite: Vec<(f64, f64)> = coords
        .iter()
        .copied()
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .collect();
    let Some(&(x0, y0)) = finite.first() else {
        return String::new();
    };
    let mut d = format!("M {x0:.1} {y0:.1}");
    if !smooth || finite.len() < 3 {
        for &(x, y) in &finite[1..] {
            d.push_str(&format!(" L {x:.1} {y:.1}"));
        }
        return d;
    }
    for i in 0..(finite.len() - 1) {
        let p0 = finite[i.saturating_sub(1)];
        let p1 = finite[i];
        let p2 = finite[i + 1];
        let p3 = finite[(i + 2).min(finite.len() - 1)];
        let c1x = p1.0 + (p2.0 - p0.0) / 6.0;
        let c1y = p1.1 + (p2.1 - p0.1) / 6.0;
        let c2x = p2.0 - (p3.0 - p1.0) / 6.0;
        let c2y = p2.1 - (p3.1 - p1.1) / 6.0;
        d.push_str(&format!(
            " C {c1x:.1} {c1y:.1} {c2x:.1} {c2y:.1} {:.1} {:.1}",
            p2.0, p2.1
        ));
    }
    d
}

/// Builds an SVG `<path>` `d` attribute for a pie slice centered at `(cx, cy)`.
pub fn pie_arc_path(cx: f64, cy: f64, radius: f64, start_rad: f64, end_rad: f64) -> String {
    if !cx.is_finite()
        || !cy.is_finite()
        || !radius.is_finite()
        || radius <= 0.0
        || !start_rad.is_finite()
        || !end_rad.is_finite()
    {
        return String::new();
    }
    let sweep = end_rad - start_rad;
    if sweep >= std::f64::consts::TAU - 1e-6 {
        let mid_rad = start_rad + std::f64::consts::PI;
        let x1 = cx + radius * start_rad.cos();
        let y1 = cy + radius * start_rad.sin();
        let xm = cx + radius * mid_rad.cos();
        let ym = cy + radius * mid_rad.sin();
        return format!(
            "M {x1:.2} {y1:.2} A {radius:.2} {radius:.2} 0 1 1 {xm:.2} {ym:.2} A {radius:.2} {radius:.2} 0 1 1 {x1:.2} {y1:.2} Z"
        );
    }
    let x1 = cx + radius * start_rad.cos();
    let y1 = cy + radius * start_rad.sin();
    let x2 = cx + radius * end_rad.cos();
    let y2 = cy + radius * end_rad.sin();
    let large_arc = if sweep > std::f64::consts::PI { 1 } else { 0 };
    format!("M {cx:.2} {cy:.2} L {x1:.2} {y1:.2} A {radius:.2} {radius:.2} 0 {large_arc} 1 {x2:.2} {y2:.2} Z")
}

/// Builds an SVG `<path>` `d` attribute for a donut ring slice centered at `(cx, cy)`.
pub fn donut_arc_path(
    cx: f64,
    cy: f64,
    outer_r: f64,
    inner_r: f64,
    start_rad: f64,
    end_rad: f64,
) -> String {
    if !cx.is_finite()
        || !cy.is_finite()
        || !outer_r.is_finite()
        || outer_r <= 0.0
        || !inner_r.is_finite()
        || !start_rad.is_finite()
        || !end_rad.is_finite()
    {
        return String::new();
    }
    if inner_r <= 0.5 {
        return pie_arc_path(cx, cy, outer_r, start_rad, end_rad);
    }
    let sweep = end_rad - start_rad;
    if sweep >= std::f64::consts::TAU - 1e-6 {
        let mid_rad = start_rad + std::f64::consts::PI;
        let ox1 = cx + outer_r * start_rad.cos();
        let oy1 = cy + outer_r * start_rad.sin();
        let oxm = cx + outer_r * mid_rad.cos();
        let oym = cy + outer_r * mid_rad.sin();
        let ix1 = cx + inner_r * start_rad.cos();
        let iy1 = cy + inner_r * start_rad.sin();
        let ixm = cx + inner_r * mid_rad.cos();
        let iym = cy + inner_r * mid_rad.sin();
        return format!(
            "M {ox1:.2} {oy1:.2} A {outer_r:.2} {outer_r:.2} 0 1 1 {oxm:.2} {oym:.2} A {outer_r:.2} {outer_r:.2} 0 1 1 {ox1:.2} {oy1:.2} Z M {ix1:.2} {iy1:.2} A {inner_r:.2} {inner_r:.2} 0 1 0 {ixm:.2} {iym:.2} A {inner_r:.2} {inner_r:.2} 0 1 0 {ix1:.2} {iy1:.2} Z"
        );
    }
    let ox1 = cx + outer_r * start_rad.cos();
    let oy1 = cy + outer_r * start_rad.sin();
    let ox2 = cx + outer_r * end_rad.cos();
    let oy2 = cy + outer_r * end_rad.sin();
    let ix2 = cx + inner_r * end_rad.cos();
    let iy2 = cy + inner_r * end_rad.sin();
    let ix1 = cx + inner_r * start_rad.cos();
    let iy1 = cy + inner_r * start_rad.sin();
    let large_arc = if sweep > std::f64::consts::PI { 1 } else { 0 };
    format!(
        "M {ox1:.2} {oy1:.2} A {outer_r:.2} {outer_r:.2} 0 {large_arc} 1 {ox2:.2} {oy2:.2} L {ix2:.2} {iy2:.2} A {inner_r:.2} {inner_r:.2} 0 {large_arc} 0 {ix1:.2} {iy1:.2} Z"
    )
}

/// Returns the index of the nearest point along the X axis inside `[pad_l, pad_l + plot_w]`.
pub fn nearest_point_index(rel_x: f64, pad_l: f64, plot_w: f64, count: usize) -> Option<usize> {
    if count == 0 || plot_w <= f64::EPSILON {
        return None;
    }
    if count == 1 {
        return Some(0);
    }
    let t = ((rel_x - pad_l) / plot_w).clamp(0.0, 1.0);
    Some((t * (count - 1) as f64).round() as usize)
}

const DEFAULT_PALETTE: &[&str] = &[
    "#3b82f6", "#10b981", "#f59e0b", "#ef4444", "#8b5cf6", "#06b6d4",
];

#[derive(Clone, Copy)]
struct ChartContext {
    kind: ReadSignal<ChartKind>,
    renderer: ReadSignal<ChartRenderer>,
    canvas_threshold: usize,
    max_points: Option<usize>,
    smooth: bool,
    show_grid: bool,
    show_axes: bool,
    inner_radius: f64,
    series: ReadSignal<Vec<ChartSeries>>,
    candles: ReadSignal<Vec<CandlePoint>>,
    active: Signal<Option<ActiveDatum>>,
    hidden_series: Signal<BTreeSet<String>>,
    width: f64,
    height: f64,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Visualization type (`Line`, `Bar`, `StackedBar`, `Area`, `Pie`, `Scatter`, `Sparkline`, `Candlestick`).
    #[props(default)]
    pub kind: ReadSignal<ChartKind>,

    /// Rendering backend (`Svg`, `Canvas`, or `Auto`).
    #[props(default)]
    pub renderer: ReadSignal<ChartRenderer>,

    /// Point threshold above which [`ChartRenderer::Auto`] switches to `<canvas>`.
    #[props(default = 1_500)]
    pub canvas_threshold: usize,

    /// Optional LTTB downsampling cap per series (`>= 3`).
    #[props(default)]
    pub max_points: Option<usize>,

    /// Use smooth cubic Bezier curves for `Line`, `Area`, and `Sparkline`.
    #[props(default = false)]
    pub smooth: bool,

    /// Show horizontal gridlines on Cartesian charts.
    #[props(default = true)]
    pub show_grid: bool,

    /// Show Y and X axis tick labels on Cartesian charts.
    #[props(default = true)]
    pub show_axes: bool,

    /// Donut inner radius ratio (`0.0..=0.85`) for [`ChartKind::Pie`].
    #[props(default = 0.0)]
    pub inner_radius: f64,

    /// Data series for Line, Bar, StackedBar, Area, Pie, Scatter, and Sparkline charts.
    #[props(default)]
    pub series: ReadSignal<Vec<ChartSeries>>,

    /// OHLC candle points for [`ChartKind::Candlestick`].
    #[props(default)]
    pub candles: ReadSignal<Vec<CandlePoint>>,

    /// Chart viewport width in logical pixels. Defaults to `600.0`.
    #[props(default = 600.0)]
    pub width: f64,

    /// Chart viewport height in logical pixels. Defaults to `260.0`.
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

/// Root chart figure container providing reactive chart data, renderer selection, and state.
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
///             smooth: true,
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
    let mut active = use_signal(|| None::<ActiveDatum>);
    let hidden_series = use_signal(BTreeSet::<String>::new);
    let kind_sig = props.kind;
    use_effect(move || {
        let _ = kind_sig();
        active.set(None);
    });

    use_context_provider(|| ChartContext {
        kind: props.kind,
        renderer: props.renderer,
        canvas_threshold: props.canvas_threshold,
        max_points: props.max_points,
        smooth: props.smooth,
        show_grid: props.show_grid,
        show_axes: props.show_axes,
        inner_radius: if props.inner_radius.is_finite() {
            props.inner_radius.clamp(0.0, 0.85)
        } else {
            0.0
        },
        series: props.series,
        candles: props.candles,
        active,
        hidden_series,
        width: if props.width.is_finite() {
            props.width.clamp(100.0, 8192.0)
        } else {
            640.0
        },
        height: if props.height.is_finite() {
            props.height.clamp(40.0, 8192.0)
        } else {
            320.0
        },
    });

    let kind = (props.kind)();
    let renderer = (props.renderer)();
    rsx! {
        figure {
            "aria-label": "{props.aria_label}",
            "data-chart-root": "",
            "data-kind": kind.as_str(),
            "data-renderer": renderer.as_str(),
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
    /// Title or actions rendered above the chart canvas.
    pub children: Element,
}

/// Header slot rendered above [`Canvas`].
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
    /// Additional HTML attributes applied to the figcaption title.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Title text.
    pub children: Element,
}

/// Accessible `<figcaption>` title for a chart.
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
    /// Accessible label for the `<svg>` or `<canvas>` graphic.
    #[props(default = "Chart plot".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes applied to the chart element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

fn prepare_visible_series(
    all_series: &[ChartSeries],
    hidden: &BTreeSet<String>,
    max_points: Option<usize>,
) -> Vec<(usize, ChartSeries)> {
    all_series
        .iter()
        .enumerate()
        .filter(|(_, s)| !hidden.contains(&s.name))
        .map(|(orig_idx, s)| {
            let pts = match max_points {
                Some(cap) if s.points.len() > cap && cap >= 3 => lttb_downsample(&s.points, cap),
                _ => s.points.clone(),
            };
            (
                orig_idx,
                ChartSeries {
                    name: s.name.clone(),
                    points: pts,
                    color: s.color.clone(),
                },
            )
        })
        .collect()
}

fn compute_bounds_for_kind(
    kind: ChartKind,
    visible: &[(usize, ChartSeries)],
    candles: &[CandlePoint],
) -> (f64, f64, Vec<f64>) {
    let mut all_vals = Vec::new();
    match kind {
        ChartKind::StackedBar => {
            let max_len = visible
                .iter()
                .map(|(_, s)| s.points.len())
                .max()
                .unwrap_or(0);
            for pi in 0..max_len {
                let sum: f64 = visible
                    .iter()
                    .filter_map(|(_, s)| {
                        s.points
                            .get(pi)
                            .filter(|p| p.value.is_finite())
                            .map(|p| p.value.max(0.0))
                    })
                    .sum();
                all_vals.push(sum);
            }
        }
        ChartKind::Candlestick => {
            for c in candles {
                if c.low.is_finite() {
                    all_vals.push(c.low);
                }
                if c.high.is_finite() {
                    all_vals.push(c.high);
                }
            }
        }
        _ => {
            for (_, s) in visible {
                for p in &s.points {
                    if p.value.is_finite() {
                        all_vals.push(p.value);
                    }
                }
            }
        }
    }
    let (raw_min, raw_max) = normalize_bounds(&all_vals);
    let ticks = nice_ticks(raw_min, raw_max, 5);
    let nice_min = ticks.first().copied().unwrap_or(raw_min);
    let nice_max = ticks.last().copied().unwrap_or(raw_max);
    (nice_min, nice_max, ticks)
}

#[cfg(target_arch = "wasm32")]
fn scale_canvas_coords(
    canvas_id: &str,
    logical_w: f64,
    logical_h: f64,
    raw_x: f64,
    raw_y: f64,
) -> (f64, f64) {
    let Some(window) = web_sys::window() else {
        return (raw_x, raw_y);
    };
    let Some(document) = window.document() else {
        return (raw_x, raw_y);
    };
    let Some(el) = document.get_element_by_id(canvas_id) else {
        return (raw_x, raw_y);
    };
    let rect = el.get_bounding_client_rect();
    let rw = rect.width();
    let rh = rect.height();
    let sx = if rw > 1.0 { logical_w / rw } else { 1.0 };
    let sy = if rh > 1.0 { logical_h / rh } else { 1.0 };
    (raw_x * sx, raw_y * sy)
}

#[cfg(not(target_arch = "wasm32"))]
fn scale_canvas_coords(
    _canvas_id: &str,
    _logical_w: f64,
    _logical_h: f64,
    raw_x: f64,
    raw_y: f64,
) -> (f64, f64) {
    (raw_x, raw_y)
}

#[allow(clippy::too_many_arguments)]
fn resolve_canvas_datum(
    kind: ChartKind,
    visible: &[(usize, ChartSeries)],
    candles: &[CandlePoint],
    width: f64,
    height: f64,
    pad_l: f64,
    pad_t: f64,
    plot_w: f64,
    plot_h: f64,
    inner_radius: f64,
    rel_x: f64,
    rel_y: f64,
) -> Option<ActiveDatum> {
    match kind {
        ChartKind::Candlestick => {
            if candles.is_empty() {
                return None;
            }
            let slot_w = plot_w / candles.len() as f64;
            let raw_idx = ((rel_x - pad_l) / slot_w).floor() as isize;
            let idx = raw_idx.clamp(0, candles.len().saturating_sub(1) as isize) as usize;
            let c = &candles[idx];
            let cx = pad_l + (idx as f64 + 0.5) * slot_w;
            Some(ActiveDatum {
                series: "OHLC".to_string(),
                label: c.label.clone(),
                value: format!(
                    "O:{:.1} H:{:.1} L:{:.1} C:{:.1}",
                    c.open, c.high, c.low, c.close
                ),
                crosshair_x: Some(cx),
            })
        }
        ChartKind::Pie => {
            let (_, first) = visible.first()?;
            let total: f64 = first
                .points
                .iter()
                .filter(|p| p.value.is_finite())
                .map(|p| p.value.max(0.0))
                .sum();
            if !total.is_finite() || total <= f64::EPSILON {
                return None;
            }
            let cx = width / 2.0;
            let cy = height / 2.0;
            let outer_r = (plot_w.min(plot_h) / 2.0 - 4.0).max(20.0);
            let inner_r = outer_r * inner_radius.clamp(0.0, 0.85);
            let dx = rel_x - cx;
            let dy = rel_y - cy;
            let dist = dx.hypot(dy);
            if dist < inner_r || dist > outer_r {
                return None;
            }
            let mut theta = dy.atan2(dx) + std::f64::consts::FRAC_PI_2;
            if theta < 0.0 {
                theta += std::f64::consts::TAU;
            }
            let mut acc = 0.0;
            for p in &first.points {
                if !p.value.is_finite() {
                    continue;
                }
                let sweep = (p.value.max(0.0) / total) * std::f64::consts::TAU;
                if theta >= acc && theta <= acc + sweep {
                    return Some(ActiveDatum {
                        series: "Pie".to_string(),
                        label: p.label.clone(),
                        value: format!("{:.1}", p.value),
                        crosshair_x: None,
                    });
                }
                acc += sweep;
            }
            None
        }
        ChartKind::Bar | ChartKind::StackedBar => {
            let group_count = visible
                .iter()
                .map(|(_, s)| s.points.len())
                .max()
                .unwrap_or(0);
            if group_count == 0 {
                return None;
            }
            let group_w = plot_w / group_count as f64;
            let raw_idx = ((rel_x - pad_l) / group_w).floor() as isize;
            let idx = raw_idx.clamp(0, group_count.saturating_sub(1) as isize) as usize;
            let cx = pad_l + (idx as f64 + 0.5) * group_w;
            let (_, s) = visible.first()?;
            let pt = s.points.get(idx)?;
            Some(ActiveDatum {
                series: s.name.clone(),
                label: pt.label.clone(),
                value: format!("{:.2}", pt.value),
                crosshair_x: Some(cx),
            })
        }
        ChartKind::Line | ChartKind::Area | ChartKind::Scatter | ChartKind::Sparkline => {
            let (min_v, max_v, _) = compute_bounds_for_kind(kind, visible, candles);
            let span = (max_v - min_v).max(f64::EPSILON);
            let map_y = |v: f64| pad_t + plot_h * (1.0 - ((v - min_v) / span));
            let mut best: Option<(f64, ActiveDatum)> = None;
            for (_, s) in visible {
                if let Some(idx) = nearest_point_index(rel_x, pad_l, plot_w, s.points.len()) {
                    let pt = &s.points[idx];
                    let denom = s.points.len().saturating_sub(1).max(1) as f64;
                    let px = pad_l + (idx as f64 / denom) * plot_w;
                    let py = map_y(pt.value);
                    let dist = (rel_x - px).hypot(rel_y - py);
                    if best.as_ref().is_none_or(|(d, _)| dist < *d) {
                        best = Some((
                            dist,
                            ActiveDatum {
                                series: s.name.clone(),
                                label: pt.label.clone(),
                                value: format!("{:.2}", pt.value),
                                crosshair_x: Some(px),
                            },
                        ));
                    }
                }
            }
            best.map(|(_, d)| d)
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[allow(clippy::too_many_arguments)]
fn draw_canvas_2d(
    canvas_id: &str,
    kind: ChartKind,
    visible: &[(usize, ChartSeries)],
    candles: &[CandlePoint],
    width: f64,
    height: f64,
    smooth: bool,
    show_grid: bool,
    show_axes: bool,
    inner_radius: f64,
    active: Option<&ActiveDatum>,
) {
    use wasm_bindgen::{JsCast, JsValue};
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(el) = document.get_element_by_id(canvas_id) else {
        return;
    };
    let Ok(canvas) = el.dyn_into::<web_sys::HtmlCanvasElement>() else {
        return;
    };

    let dpr = window.device_pixel_ratio().max(1.0);
    let target_w = (width * dpr).round() as u32;
    let target_h = (height * dpr).round() as u32;
    if canvas.width() != target_w {
        canvas.set_width(target_w);
    }
    if canvas.height() != target_h {
        canvas.set_height(target_h);
    }

    let (text_color, surface_color) = window
        .get_computed_style(&canvas)
        .ok()
        .flatten()
        .map(|cs| {
            let fg = cs
                .get_property_value("color")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "rgb(113, 113, 122)".to_string());
            let bg = cs
                .get_property_value("--primary-color-1")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "#ffffff".to_string());
            (fg, bg)
        })
        .unwrap_or_else(|| ("rgb(113, 113, 122)".to_string(), "#ffffff".to_string()));

    let Ok(Some(raw_ctx)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(ctx) = raw_ctx.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
        return;
    };

    let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
    ctx.clear_rect(0.0, 0.0, width, height);

    let is_spark = kind == ChartKind::Sparkline;
    let pad_l = if is_spark {
        4.0
    } else if show_axes {
        46.0
    } else {
        16.0
    };
    let pad_r = if is_spark { 4.0 } else { 16.0 };
    let pad_t = if is_spark { 4.0 } else { 16.0 };
    let pad_b = if is_spark {
        4.0
    } else if show_axes {
        32.0
    } else {
        16.0
    };
    let plot_w = (width - pad_l - pad_r).max(10.0);
    let plot_h = (height - pad_t - pad_b).max(10.0);
    let (min_v, max_v, ticks) = compute_bounds_for_kind(kind, visible, candles);
    let span = (max_v - min_v).max(f64::EPSILON);
    let map_y = |v: f64| pad_t + plot_h * (1.0 - ((v - min_v) / span));

    if !is_spark && kind != ChartKind::Pie && show_grid {
        let dash = js_sys::Array::new();
        dash.push(&JsValue::from_f64(3.0));
        dash.push(&JsValue::from_f64(4.0));
        let _ = ctx.set_line_dash(&dash);
        ctx.set_stroke_style_str(&text_color);
        ctx.set_global_alpha(0.14);
        ctx.set_line_width(1.0);
        for &tick in &ticks {
            let gy = map_y(tick);
            ctx.begin_path();
            ctx.move_to(pad_l, gy);
            ctx.line_to(width - pad_r, gy);
            ctx.stroke();
        }
        let _ = ctx.set_line_dash(&js_sys::Array::new());
        ctx.set_global_alpha(1.0);
    }

    if !is_spark && kind != ChartKind::Pie && show_axes {
        ctx.set_fill_style_str(&text_color);
        ctx.set_global_alpha(0.65);
        ctx.set_font("10px sans-serif");
        ctx.set_text_align("right");
        ctx.set_text_baseline("middle");
        for &tick in &ticks {
            let gy = map_y(tick);
            let _ = ctx.fill_text(&format_tick(tick), pad_l - 8.0, gy);
        }

        let x_labels: Vec<String> = if kind == ChartKind::Candlestick {
            candles.iter().map(|c| c.label.clone()).collect()
        } else {
            visible
                .first()
                .map(|(_, s)| s.points.iter().map(|p| p.label.clone()).collect())
                .unwrap_or_default()
        };
        if !x_labels.is_empty() {
            let label_stride = (x_labels.len() / 6).max(1);
            let denom = x_labels.len().saturating_sub(1).max(1) as f64;
            let len_f = x_labels.len().max(1) as f64;
            ctx.set_text_align("center");
            ctx.set_text_baseline("alphabetic");
            for (li, lbl) in x_labels.iter().enumerate() {
                if li % label_stride != 0 && li + 1 != x_labels.len() {
                    continue;
                }
                let lx = match kind {
                    ChartKind::Bar | ChartKind::StackedBar | ChartKind::Candlestick => {
                        pad_l + (li as f64 + 0.5) * (plot_w / len_f)
                    }
                    _ => pad_l + (li as f64 / denom) * plot_w,
                };
                let _ = ctx.fill_text(lbl, lx, height - 10.0);
            }
        }
        ctx.set_global_alpha(1.0);
    }

    match kind {
        ChartKind::Line | ChartKind::Area | ChartKind::Sparkline => {
            for (orig_idx, s) in visible {
                if s.points.is_empty() {
                    continue;
                }
                let color = s
                    .color
                    .as_deref()
                    .unwrap_or(DEFAULT_PALETTE[*orig_idx % DEFAULT_PALETTE.len()]);
                let denom = s.points.len().saturating_sub(1).max(1) as f64;
                let coords: Vec<(f64, f64)> = s
                    .points
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (pad_l + (i as f64 / denom) * plot_w, map_y(p.value)))
                    .collect();

                if kind == ChartKind::Area && coords.len() >= 2 {
                    ctx.begin_path();
                    ctx.move_to(coords[0].0, pad_t + plot_h);
                    ctx.line_to(coords[0].0, coords[0].1);
                    if smooth && coords.len() >= 3 {
                        for i in 0..(coords.len() - 1) {
                            let p0 = coords[i.saturating_sub(1)];
                            let p1 = coords[i];
                            let p2 = coords[i + 1];
                            let p3 = coords[(i + 2).min(coords.len() - 1)];
                            let c1x = p1.0 + (p2.0 - p0.0) / 6.0;
                            let c1y = p1.1 + (p2.1 - p0.1) / 6.0;
                            let c2x = p2.0 - (p3.0 - p1.0) / 6.0;
                            let c2y = p2.1 - (p3.1 - p1.1) / 6.0;
                            ctx.bezier_curve_to(c1x, c1y, c2x, c2y, p2.0, p2.1);
                        }
                    } else {
                        for &(x, y) in &coords[1..] {
                            ctx.line_to(x, y);
                        }
                    }
                    ctx.line_to(coords[coords.len() - 1].0, pad_t + plot_h);
                    ctx.close_path();
                    let grad = ctx.create_linear_gradient(0.0, pad_t, 0.0, pad_t + plot_h);
                    let _ = grad.add_color_stop(0.0, color);
                    let _ = grad.add_color_stop(1.0, "rgba(0,0,0,0)");
                    ctx.set_global_alpha(0.32);
                    ctx.set_fill_style_canvas_gradient(&grad);
                    ctx.fill();
                    ctx.set_global_alpha(1.0);
                }

                ctx.begin_path();
                ctx.set_stroke_style_str(color);
                ctx.set_line_width(if is_spark { 1.75 } else { 2.25 });
                ctx.set_line_join("round");
                ctx.set_line_cap("round");
                ctx.move_to(coords[0].0, coords[0].1);
                if smooth && coords.len() >= 3 {
                    for i in 0..(coords.len() - 1) {
                        let p0 = coords[i.saturating_sub(1)];
                        let p1 = coords[i];
                        let p2 = coords[i + 1];
                        let p3 = coords[(i + 2).min(coords.len() - 1)];
                        let c1x = p1.0 + (p2.0 - p0.0) / 6.0;
                        let c1y = p1.1 + (p2.1 - p0.1) / 6.0;
                        let c2x = p2.0 - (p3.0 - p1.0) / 6.0;
                        let c2y = p2.1 - (p3.1 - p1.1) / 6.0;
                        ctx.bezier_curve_to(c1x, c1y, c2x, c2y, p2.0, p2.1);
                    }
                } else {
                    for &(x, y) in &coords[1..] {
                        ctx.line_to(x, y);
                    }
                }
                ctx.stroke();

                if !is_spark {
                    for (pi, &(px, py)) in coords.iter().enumerate() {
                        let pt_label = s.points.get(pi).map(|p| p.label.as_str()).unwrap_or("");
                        let is_active =
                            active.is_some_and(|d| d.series == s.name && d.label == pt_label);
                        if is_active {
                            ctx.begin_path();
                            ctx.set_fill_style_str(color);
                            ctx.set_global_alpha(0.22);
                            let _ = ctx.arc(px, py, 8.0, 0.0, std::f64::consts::TAU);
                            ctx.fill();
                            ctx.set_global_alpha(1.0);
                        }
                        ctx.begin_path();
                        ctx.set_fill_style_str(color);
                        let r = if is_active { 4.5 } else { 3.25 };
                        let _ = ctx.arc(px, py, r, 0.0, std::f64::consts::TAU);
                        ctx.fill();
                        ctx.set_stroke_style_str(&surface_color);
                        ctx.set_line_width(1.5);
                        ctx.stroke();
                    }
                }
            }
        }
        ChartKind::Scatter => {
            for (orig_idx, s) in visible {
                let color = s
                    .color
                    .as_deref()
                    .unwrap_or(DEFAULT_PALETTE[*orig_idx % DEFAULT_PALETTE.len()]);
                let denom = s.points.len().saturating_sub(1).max(1) as f64;
                ctx.set_fill_style_str(color);
                ctx.set_global_alpha(0.85);
                for (i, p) in s.points.iter().enumerate() {
                    let x = pad_l + (i as f64 / denom) * plot_w;
                    let y = map_y(p.value);
                    ctx.begin_path();
                    let _ = ctx.arc(x, y, 4.5, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                }
                ctx.set_global_alpha(1.0);
            }
        }
        ChartKind::Bar => {
            let group_count = visible
                .iter()
                .map(|(_, s)| s.points.len())
                .max()
                .unwrap_or(1)
                .max(1);
            let s_count = visible.len().max(1) as f64;
            let group_w = plot_w / group_count as f64;
            let bar_w = (group_w * 0.72 / s_count).max(4.0);
            for (pos, (orig_idx, s)) in visible.iter().enumerate() {
                let color = s
                    .color
                    .as_deref()
                    .unwrap_or(DEFAULT_PALETTE[*orig_idx % DEFAULT_PALETTE.len()]);
                ctx.set_fill_style_str(color);
                for (pi, p) in s.points.iter().enumerate() {
                    let x = pad_l + pi as f64 * group_w + (group_w * 0.14) + pos as f64 * bar_w;
                    let y = map_y(p.value);
                    let bh = ((pad_t + plot_h) - y).max(1.0);
                    ctx.fill_rect(x, y, (bar_w - 2.0).max(2.0), bh);
                }
            }
        }
        ChartKind::StackedBar => {
            let group_count = visible
                .iter()
                .map(|(_, s)| s.points.len())
                .max()
                .unwrap_or(1)
                .max(1);
            let group_w = plot_w / group_count as f64;
            let bar_w = (group_w * 0.64).max(2.0);
            let mut bases = vec![0.0f64; group_count];
            for (orig_idx, s) in visible {
                let color = s
                    .color
                    .as_deref()
                    .unwrap_or(DEFAULT_PALETTE[*orig_idx % DEFAULT_PALETTE.len()]);
                ctx.set_fill_style_str(color);
                for (pi, p) in s.points.iter().enumerate() {
                    let v = p.value.max(0.0);
                    let y0 = map_y(bases[pi]);
                    let y1 = map_y(bases[pi] + v);
                    bases[pi] += v;
                    let x = pad_l + pi as f64 * group_w + (group_w - bar_w) * 0.5;
                    ctx.fill_rect(x, y1, bar_w, (y0 - y1).max(1.0));
                }
            }
        }
        ChartKind::Pie => {
            let cx = width / 2.0;
            let cy = height / 2.0;
            let outer_r = (plot_w.min(plot_h) / 2.0 - 4.0).max(20.0);
            let inner_r = outer_r * inner_radius.clamp(0.0, 0.85);
            if let Some((_, first)) = visible.first() {
                let total: f64 = first
                    .points
                    .iter()
                    .filter(|p| p.value.is_finite())
                    .map(|p| p.value.max(0.0))
                    .sum();
                let denom = total.max(f64::EPSILON);
                let mut angle = -std::f64::consts::FRAC_PI_2;
                for (pi, p) in first.points.iter().enumerate() {
                    if !p.value.is_finite() {
                        continue;
                    }
                    let val = p.value.max(0.0);
                    if val <= 0.0 {
                        continue;
                    }
                    let sweep = (val / denom) * std::f64::consts::TAU;
                    if !sweep.is_finite() || sweep <= 0.0 {
                        continue;
                    }
                    let color = DEFAULT_PALETTE[pi % DEFAULT_PALETTE.len()];
                    ctx.begin_path();
                    let _ = ctx.arc(cx, cy, outer_r, angle, angle + sweep);
                    if inner_r > 0.5 {
                        let _ =
                            ctx.arc_with_anticlockwise(cx, cy, inner_r, angle + sweep, angle, true);
                    } else {
                        ctx.line_to(cx, cy);
                    }
                    ctx.close_path();
                    ctx.set_fill_style_str(color);
                    ctx.fill();
                    ctx.set_stroke_style_str(&surface_color);
                    ctx.set_line_width(1.5);
                    ctx.stroke();
                    angle += sweep;
                }
                if inner_r > 18.0 {
                    let (kpi_val, kpi_lbl) = match active {
                        Some(d) if d.series == "Pie" => (d.value.clone(), d.label.clone()),
                        _ => (format_tick(total), "Total".to_string()),
                    };
                    ctx.set_fill_style_str(&text_color);
                    ctx.set_text_align("center");
                    ctx.set_text_baseline("middle");
                    ctx.set_font("700 18px sans-serif");
                    ctx.set_global_alpha(1.0);
                    let _ = ctx.fill_text(&kpi_val, cx, cy - 5.0);
                    ctx.set_font("500 11px sans-serif");
                    ctx.set_global_alpha(0.65);
                    let _ = ctx.fill_text(&kpi_lbl, cx, cy + 13.0);
                    ctx.set_global_alpha(1.0);
                }
            }
        }
        ChartKind::Candlestick => {
            let count = candles.len().max(1) as f64;
            let slot_w = plot_w / count;
            let body_w = (slot_w * 0.5).clamp(4.0, 20.0);
            for (ci, c) in candles.iter().enumerate() {
                let cx = pad_l + (ci as f64 + 0.5) * slot_w;
                let y_high = map_y(c.high);
                let y_low = map_y(c.low);
                let y_open = map_y(c.open);
                let y_close = map_y(c.close);
                let color = if c.close >= c.open {
                    "#10b981"
                } else {
                    "#ef4444"
                };
                ctx.set_stroke_style_str(color);
                ctx.set_line_width(1.5);
                ctx.begin_path();
                ctx.move_to(cx, y_high);
                ctx.line_to(cx, y_low);
                ctx.stroke();

                ctx.set_fill_style_str(color);
                ctx.fill_rect(
                    cx - body_w / 2.0,
                    y_open.min(y_close),
                    body_w,
                    (y_open - y_close).abs().max(2.0),
                );
            }
        }
    }

    if let Some(cx) = active.and_then(|d| d.crosshair_x) {
        if kind != ChartKind::Pie && !is_spark {
            let dash = js_sys::Array::new();
            dash.push(&JsValue::from_f64(3.0));
            dash.push(&JsValue::from_f64(3.0));
            let _ = ctx.set_line_dash(&dash);
            ctx.set_stroke_style_str(&text_color);
            ctx.set_global_alpha(0.42);
            ctx.set_line_width(1.0);
            ctx.begin_path();
            ctx.move_to(cx, pad_t);
            ctx.line_to(cx, pad_t + plot_h);
            ctx.stroke();
            let _ = ctx.set_line_dash(&js_sys::Array::new());
            ctx.set_global_alpha(1.0);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::too_many_arguments)]
fn draw_canvas_2d(
    _canvas_id: &str,
    _kind: ChartKind,
    _visible: &[(usize, ChartSeries)],
    _candles: &[CandlePoint],
    _width: f64,
    _height: f64,
    _smooth: bool,
    _show_grid: bool,
    _show_axes: bool,
    _inner_radius: f64,
    _active: Option<&ActiveDatum>,
) {
}

/// Interactive chart plot supporting crisp SVG and high-speed HiDPI HTML5 `<canvas>`.
#[component]
pub fn Canvas(props: CanvasProps) -> Element {
    let mut ctx: ChartContext = use_context();
    let kind = (ctx.kind)();
    let renderer = (ctx.renderer)();
    let all_series = (ctx.series)();
    let hidden = (ctx.hidden_series)();
    let candles = (ctx.candles)();
    let visible = prepare_visible_series(&all_series, &hidden, ctx.max_points);

    let total_points: usize = visible.iter().map(|(_, s)| s.points.len()).sum::<usize>()
        + if kind == ChartKind::Candlestick {
            candles.len()
        } else {
            0
        };
    // HTML5 Canvas 2D drawing is only backed by `web_sys` on `wasm32`.
    // On Blitz Native and Desktop targets, automatically fall back to crisp SVG
    // rendering so `ChartRenderer::Canvas` and `ChartRenderer::Auto` never render
    // a blank `<canvas>`.
    let use_canvas = cfg!(target_arch = "wasm32")
        && renderer.should_use_canvas(total_points, ctx.canvas_threshold);

    let w = ctx.width;
    let h = ctx.height;
    let is_spark = kind == ChartKind::Sparkline;
    let pad_l = if is_spark {
        4.0
    } else if ctx.show_axes {
        46.0
    } else {
        16.0
    };
    let pad_r = if is_spark { 4.0 } else { 16.0 };
    let pad_t = if is_spark { 4.0 } else { 16.0 };
    let pad_b = if is_spark {
        4.0
    } else if ctx.show_axes {
        32.0
    } else {
        16.0
    };
    let plot_w = (w - pad_l - pad_r).max(10.0);
    let plot_h = (h - pad_t - pad_b).max(10.0);
    let view_box = format!("0 0 {w} {h}");
    let canvas_id = crate::use_unique_id();
    let crosshair_x = (ctx.active)().and_then(|d| d.crosshair_x);

    // Unconditional reactive effect: always redraws when kind, renderer, series,
    // candles, legend visibility, or active hover datum changes.
    use_effect(move || {
        let eff_kind = (ctx.kind)();
        let eff_renderer = (ctx.renderer)();
        let eff_series = (ctx.series)();
        let eff_hidden = (ctx.hidden_series)();
        let eff_candles = (ctx.candles)();
        let eff_active = (ctx.active)();
        let eff_visible = prepare_visible_series(&eff_series, &eff_hidden, ctx.max_points);
        let eff_total: usize = eff_visible
            .iter()
            .map(|(_, s)| s.points.len())
            .sum::<usize>()
            + if eff_kind == ChartKind::Candlestick {
                eff_candles.len()
            } else {
                0
            };
        if !eff_renderer.should_use_canvas(eff_total, ctx.canvas_threshold) {
            return;
        }
        draw_canvas_2d(
            &canvas_id(),
            eff_kind,
            &eff_visible,
            &eff_candles,
            w,
            h,
            ctx.smooth,
            ctx.show_grid,
            ctx.show_axes,
            ctx.inner_radius,
            eff_active.as_ref(),
        );
    });

    let (min_v, max_v, ticks) = compute_bounds_for_kind(kind, &visible, &candles);
    let span = (max_v - min_v).max(f64::EPSILON);
    let map_y = |v: f64| pad_t + plot_h * (1.0 - ((v - min_v) / span));

    if use_canvas {
        let style_attr =
            format!("aspect-ratio: {w} / {h}; width: 100%; height: auto; display: block;");
        let cid_move = canvas_id();
        let cid_click = cid_move.clone();
        let visible_move = visible.clone();
        let visible_click = visible.clone();
        let candles_move = candles.clone();
        let candles_click = candles.clone();
        return rsx! {
            canvas {
                id: "{canvas_id()}",
                role: "img",
                "aria-label": "{props.aria_label}",
                style: "{style_attr}",
                "data-chart-canvas": "",
                "data-renderer": "canvas",
                "data-kind": kind.as_str(),
                "data-point-count": "{total_points}",
                onpointermove: move |evt| {
                    let coords = evt.element_coordinates();
                    let (rx, ry) = scale_canvas_coords(&cid_move, w, h, coords.x, coords.y);
                    let datum = resolve_canvas_datum(
                        kind,
                        &visible_move,
                        &candles_move,
                        w,
                        h,
                        pad_l,
                        pad_t,
                        plot_w,
                        plot_h,
                        ctx.inner_radius,
                        rx,
                        ry,
                    );
                    ctx.active.set(datum);
                },
                onclick: move |evt| {
                    let coords = evt.element_coordinates();
                    let (rx, ry) = scale_canvas_coords(&cid_click, w, h, coords.x, coords.y);
                    if let Some(datum) = resolve_canvas_datum(
                        kind,
                        &visible_click,
                        &candles_click,
                        w,
                        h,
                        pad_l,
                        pad_t,
                        plot_w,
                        plot_h,
                        ctx.inner_radius,
                        rx,
                        ry,
                    ) {
                        ctx.active.set(Some(datum));
                    }
                },
                onpointerleave: move |_| ctx.active.set(None),
                ..props.attributes,
            }
        };
    }

    let active_datum = (ctx.active)();
    let grad_prefix = canvas_id();
    let x_labels: Vec<String> = if kind == ChartKind::Candlestick {
        candles.iter().map(|c| c.label.clone()).collect()
    } else {
        visible
            .first()
            .map(|(_, s)| s.points.iter().map(|p| p.label.clone()).collect())
            .unwrap_or_default()
    };
    let label_stride = (x_labels.len() / 6).max(1);

    rsx! {
        svg {
            role: "img",
            "aria-label": "{props.aria_label}",
            view_box: "{view_box}",
            "data-chart-canvas": "",
            "data-renderer": "svg",
            "data-kind": kind.as_str(),
            "data-point-count": "{total_points}",
            onmouseleave: move |_| ctx.active.set(None),
            ..props.attributes,
            if kind == ChartKind::Area {
                defs {
                    for (orig_idx, s) in &visible {
                        {
                            let color = s
                                .color
                                .clone()
                                .unwrap_or_else(|| DEFAULT_PALETTE[*orig_idx % DEFAULT_PALETTE.len()].to_string());
                            let gid = format!("{grad_prefix}-area-{orig_idx}");
                            rsx! {
                                linearGradient {
                                    key: "grad-{orig_idx}",
                                    id: "{gid}",
                                    x1: "0",
                                    y1: "0",
                                    x2: "0",
                                    y2: "1",
                                    stop { offset: "0%", stop_color: "{color}", stop_opacity: "0.34" }
                                    stop { offset: "100%", stop_color: "{color}", stop_opacity: "0.02" }
                                }
                            }
                        }
                    }
                }
            }
            if !is_spark && kind != ChartKind::Pie && ctx.show_grid {
                for (ti, &tick) in ticks.iter().enumerate() {
                    {
                        let gy = map_y(tick);
                        rsx! {
                            line {
                                key: "grid-{ti}",
                                x1: "{pad_l:.1}",
                                y1: "{gy:.1}",
                                x2: "{w - pad_r:.1}",
                                y2: "{gy:.1}",
                                stroke: "currentColor",
                                stroke_opacity: "0.14",
                                stroke_dasharray: "3 4",
                                stroke_width: "1",
                            }
                        }
                    }
                }
            }
            if !is_spark && kind != ChartKind::Pie && ctx.show_axes {
                for (ti, &tick) in ticks.iter().enumerate() {
                    {
                        let gy = map_y(tick);
                        let label = format_tick(tick);
                        rsx! {
                            text {
                                key: "y-tick-{ti}",
                                x: "{pad_l - 8.0:.1}",
                                y: "{gy + 3.5:.1}",
                                text_anchor: "end",
                                font_size: "10",
                                fill: "currentColor",
                                fill_opacity: "0.6",
                                "data-chart-y-tick": "",
                                "{label}"
                            }
                        }
                    }
                }
                for (li, label) in x_labels.iter().enumerate() {
                    if li % label_stride == 0 || li + 1 == x_labels.len() {
                        {
                            let lx = if matches!(kind, ChartKind::Bar | ChartKind::StackedBar | ChartKind::Candlestick) {
                                let slot = plot_w / x_labels.len().max(1) as f64;
                                pad_l + (li as f64 + 0.5) * slot
                            } else {
                                let denom = x_labels.len().saturating_sub(1).max(1) as f64;
                                pad_l + (li as f64 / denom) * plot_w
                            };
                            rsx! {
                                text {
                                    key: "x-tick-{li}",
                                    x: "{lx:.1}",
                                    y: "{h - 10.0:.1}",
                                    text_anchor: "middle",
                                    font_size: "10",
                                    fill: "currentColor",
                                    fill_opacity: "0.6",
                                    "data-chart-x-tick": "",
                                    "{label}"
                                }
                            }
                        }
                    }
                }
            }
            match kind {
                ChartKind::Line | ChartKind::Area | ChartKind::Sparkline => rsx! {
                    for (orig_idx, s) in &visible {
                        {
                            let color = s
                                .color
                                .clone()
                                .unwrap_or_else(|| DEFAULT_PALETTE[*orig_idx % DEFAULT_PALETTE.len()].to_string());
                            let denom = s.points.len().saturating_sub(1).max(1) as f64;
                            let coords: Vec<(f64, f64)> = s
                                .points
                                .iter()
                                .enumerate()
                                .filter(|(_, p)| p.value.is_finite())
                                .map(|(i, p)| {
                                    (pad_l + (i as f64 / denom) * plot_w, map_y(p.value))
                                })
                                .filter(|(x, y)| x.is_finite() && y.is_finite())
                                .collect();
                            let d_line = line_path(&coords, ctx.smooth);
                            let area_d = if kind == ChartKind::Area && coords.len() >= 2 {
                                let first_x = coords[0].0;
                                let last_x = coords[coords.len() - 1].0;
                                format!("{d_line} L {last_x:.1} {:.1} L {first_x:.1} {:.1} Z", pad_t + plot_h, pad_t + plot_h)
                            } else {
                                String::new()
                            };
                            let s_name = s.name.clone();
                            rsx! {
                                g {
                                    key: "series-{orig_idx}",
                                    "data-chart-series": "{s.name}",
                                    if kind == ChartKind::Area && !area_d.is_empty() {
                                        path {
                                            d: "{area_d}",
                                            fill: "url(#{grad_prefix}-area-{orig_idx})",
                                        }
                                    }
                                    if !d_line.is_empty() {
                                        path {
                                            d: "{d_line}",
                                            fill: "none",
                                            stroke: "{color}",
                                            stroke_width: if is_spark { "1.75" } else { "2.25" },
                                            stroke_linejoin: "round",
                                            stroke_linecap: "round",
                                        }
                                    }
                                    if !is_spark {
                                        for (pi, p) in s.points.iter().enumerate() {
                                            if p.value.is_finite() {
                                                {
                                                    let cx = pad_l + (pi as f64 / denom) * plot_w;
                                                    let cy = map_y(p.value);
                                                    let sn = s_name.clone();
                                                    let lb = p.label.clone();
                                                    let vs = format!("{:.2}", p.value);
                                                    let sn_h = sn.clone();
                                                    let lb_h = lb.clone();
                                                    let vs_h = vs.clone();
                                                    let is_active = active_datum.as_ref().is_some_and(|d| {
                                                        d.series == s_name && d.label == p.label
                                                    });
                                                    if cx.is_finite() && cy.is_finite() {
                                                        rsx! {
                                                            g { key: "pt-{orig_idx}-{pi}",
                                                                if is_active {
                                                                    circle {
                                                                        cx: "{cx:.1}",
                                                                        cy: "{cy:.1}",
                                                                        r: "8",
                                                                        fill: "{color}",
                                                                        fill_opacity: "0.22",
                                                                    }
                                                                }
                                                                circle {
                                                                    cx: "{cx:.1}",
                                                                    cy: "{cy:.1}",
                                                                    r: if is_active { "4.5" } else { "3.25" },
                                                                    fill: "{color}",
                                                                    stroke: if is_active { "#ffffff" } else { "none" },
                                                                    stroke_width: if is_active { "1.75" } else { "0" },
                                                                    "data-chart-point": "{lb}",
                                                                    onmouseenter: move |_| {
                                                                        ctx.active.set(Some(ActiveDatum {
                                                                            series: sn_h.clone(),
                                                                            label: lb_h.clone(),
                                                                            value: vs_h.clone(),
                                                                            crosshair_x: Some(cx),
                                                                        }));
                                                                    },
                                                                    onclick: move |_| {
                                                                        ctx.active.set(Some(ActiveDatum {
                                                                            series: sn.clone(),
                                                                            label: lb.clone(),
                                                                            value: vs.clone(),
                                                                            crosshair_x: Some(cx),
                                                                        }));
                                                                    },
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        rsx! {}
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
                ChartKind::Scatter => rsx! {
                    for (orig_idx, s) in &visible {
                        {
                            let color = s
                                .color
                                .clone()
                                .unwrap_or_else(|| DEFAULT_PALETTE[*orig_idx % DEFAULT_PALETTE.len()].to_string());
                            let denom = s.points.len().saturating_sub(1).max(1) as f64;
                            let s_name = s.name.clone();
                            rsx! {
                                g {
                                    key: "scatter-{orig_idx}",
                                    "data-chart-series": "{s.name}",
                                    for (pi, p) in s.points.iter().enumerate() {
                                        if p.value.is_finite() {
                                            {
                                                let cx = pad_l + (pi as f64 / denom) * plot_w;
                                                let cy = map_y(p.value);
                                                let sn = s_name.clone();
                                                let lb = p.label.clone();
                                                let vs = format!("{:.2}", p.value);
                                                let sn_h = sn.clone();
                                                let lb_h = lb.clone();
                                                let vs_h = vs.clone();
                                                if cx.is_finite() && cy.is_finite() {
                                                    rsx! {
                                                        circle {
                                                            key: "sc-{orig_idx}-{pi}",
                                                            cx: "{cx:.1}",
                                                            cy: "{cy:.1}",
                                                            r: "4.5",
                                                            fill: "{color}",
                                                            fill_opacity: "0.85",
                                                            "data-chart-point": "{lb}",
                                                            onmouseenter: move |_| {
                                                                ctx.active.set(Some(ActiveDatum {
                                                                    series: sn_h.clone(),
                                                                    label: lb_h.clone(),
                                                                    value: vs_h.clone(),
                                                                    crosshair_x: Some(cx),
                                                                }));
                                                            },
                                                            onclick: move |_| {
                                                                ctx.active.set(Some(ActiveDatum {
                                                                    series: sn.clone(),
                                                                    label: lb.clone(),
                                                                    value: vs.clone(),
                                                                    crosshair_x: Some(cx),
                                                                }));
                                                            },
                                                        }
                                                    }
                                                } else {
                                                    rsx! {}
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                ChartKind::Bar => {
                    let group_count = visible
                        .iter()
                        .map(|(_, s)| s.points.len())
                        .max()
                        .unwrap_or(1)
                        .max(1);
                    let s_count = visible.len().max(1) as f64;
                    let group_w = plot_w / group_count as f64;
                    let bar_w = (group_w * 0.72 / s_count).max(4.0);
                    rsx! {
                        for (pos, (orig_idx, s)) in visible.iter().enumerate() {
                            {
                                let color = s
                                    .color
                                    .clone()
                                    .unwrap_or_else(|| DEFAULT_PALETTE[*orig_idx % DEFAULT_PALETTE.len()].to_string());
                                let s_name = s.name.clone();
                                rsx! {
                                    g {
                                        key: "bars-{orig_idx}",
                                        "data-chart-series": "{s.name}",
                                        for (pi, p) in s.points.iter().enumerate() {
                                            {
                                                let x = pad_l + (pi as f64) * group_w + (group_w * 0.14) + (pos as f64) * bar_w;
                                                let y = map_y(p.value);
                                                let bh = ((pad_t + plot_h) - y).max(2.0);
                                                let cx = x + bar_w / 2.0;
                                                let sn = s_name.clone();
                                                let lb = p.label.clone();
                                                let vs = format!("{:.2}", p.value);
                                                let sn_h = sn.clone();
                                                let lb_h = lb.clone();
                                                let vs_h = vs.clone();
                                                rsx! {
                                                    rect {
                                                        key: "bar-{orig_idx}-{pi}",
                                                        x: "{x:.1}",
                                                        y: "{y:.1}",
                                                        width: "{(bar_w - 2.0).max(2.0):.1}",
                                                        height: "{bh:.1}",
                                                        rx: "3",
                                                        fill: "{color}",
                                                        "data-chart-bar": "{lb}",
                                                        onmouseenter: move |_| {
                                                            ctx.active.set(Some(ActiveDatum {
                                                                series: sn_h.clone(),
                                                                label: lb_h.clone(),
                                                                value: vs_h.clone(),
                                                                crosshair_x: Some(cx),
                                                            }));
                                                        },
                                                        onclick: move |_| {
                                                            ctx.active.set(Some(ActiveDatum {
                                                                series: sn.clone(),
                                                                label: lb.clone(),
                                                                value: vs.clone(),
                                                                crosshair_x: Some(cx),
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
                },
                ChartKind::StackedBar => {
                    let group_count = visible
                        .iter()
                        .map(|(_, s)| s.points.len())
                        .max()
                        .unwrap_or(1)
                        .max(1);
                    let group_w = plot_w / group_count as f64;
                    let bar_w = (group_w * 0.64).max(4.0);
                    let mut bases = vec![0.0f64; group_count];
                    type StackedBarSegment = (usize, f64, f64, f64, String);
                    type StackedBarLayer = (usize, String, String, Vec<StackedBarSegment>);
                    let layers: Vec<StackedBarLayer> = visible
                        .iter()
                        .map(|(orig_idx, s)| {
                            let color = s
                                .color
                                .clone()
                                .unwrap_or_else(|| DEFAULT_PALETTE[*orig_idx % DEFAULT_PALETTE.len()].to_string());
                            let items = s
                                .points
                                .iter()
                                .enumerate()
                                .map(|(pi, p)| {
                                    let v = p.value.max(0.0);
                                    let y0 = map_y(bases[pi]);
                                    let y1 = map_y(bases[pi] + v);
                                    bases[pi] += v;
                                    (pi, y1, (y0 - y1).max(1.0), v, p.label.clone())
                                })
                                .collect();
                            (*orig_idx, s.name.clone(), color, items)
                        })
                        .collect();
                    rsx! {
                        for (orig_idx, s_name, color, items) in layers {
                            g {
                                key: "stack-{orig_idx}",
                                "data-chart-series": "{s_name}",
                                for (pi, y, bh, v, lb) in items {
                                    {
                                        let x = pad_l + (pi as f64) * group_w + (group_w - bar_w) / 2.0;
                                        let cx = x + bar_w / 2.0;
                                        let sn = s_name.clone();
                                        let lb_c = lb.clone();
                                        let vs = format!("{v:.2}");
                                        let sn_h = sn.clone();
                                        let lb_h = lb_c.clone();
                                        let vs_h = vs.clone();
                                        rsx! {
                                            rect {
                                                key: "stk-{orig_idx}-{pi}",
                                                x: "{x:.1}",
                                                y: "{y:.1}",
                                                width: "{bar_w:.1}",
                                                height: "{bh:.1}",
                                                rx: "2",
                                                fill: "{color}",
                                                "data-chart-bar": "{lb_c}",
                                                onmouseenter: move |_| {
                                                    ctx.active.set(Some(ActiveDatum {
                                                        series: sn_h.clone(),
                                                        label: lb_h.clone(),
                                                        value: vs_h.clone(),
                                                        crosshair_x: Some(cx),
                                                    }));
                                                },
                                                onclick: move |_| {
                                                    ctx.active.set(Some(ActiveDatum {
                                                        series: sn.clone(),
                                                        label: lb_c.clone(),
                                                        value: vs.clone(),
                                                        crosshair_x: Some(cx),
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
                ChartKind::Pie => {
                    let cx = w / 2.0;
                    let cy = h / 2.0;
                    let outer_r = (plot_w.min(plot_h) / 2.0 - 4.0).max(20.0);
                    let inner_r = outer_r * ctx.inner_radius;
                    let mut angle = -std::f64::consts::FRAC_PI_2;
                    let first = visible.first().map(|(_, s)| s.points.clone()).unwrap_or_default();
                    let total: f64 = first
                        .iter()
                        .filter(|p| p.value.is_finite())
                        .map(|p| p.value.max(0.0))
                        .sum();
                    let denom = total.max(f64::EPSILON);
                    rsx! {
                        for (pi, p) in first.iter().enumerate() {
                            if p.value.is_finite() && p.value > 0.0 {
                                {
                                    let sweep = (p.value.max(0.0) / denom) * std::f64::consts::TAU;
                                    let is_full = sweep >= std::f64::consts::TAU - 1e-6;
                                    let d = donut_arc_path(cx, cy, outer_r, inner_r, angle, angle + sweep);
                                    angle += sweep;
                                    let color = DEFAULT_PALETTE[pi % DEFAULT_PALETTE.len()];
                                    let lb = p.label.clone();
                                    let vs = format!("{:.1}", p.value);
                                    let lb_h = lb.clone();
                                    let vs_h = vs.clone();
                                    if is_full && inner_r <= 0.5 {
                                        rsx! {
                                            circle {
                                                key: "slice-{pi}",
                                                cx: "{cx:.2}",
                                                cy: "{cy:.2}",
                                                r: "{outer_r:.2}",
                                                fill: "{color}",
                                                stroke: "var(--primary-color-1, #ffffff)",
                                                stroke_width: "1.5",
                                                "data-chart-slice": "{lb}",
                                                onmouseenter: move |_| {
                                                    ctx.active.set(Some(ActiveDatum {
                                                        series: "Pie".to_string(),
                                                        label: lb_h.clone(),
                                                        value: vs_h.clone(),
                                                        crosshair_x: None,
                                                    }));
                                                },
                                                onclick: move |_| {
                                                    ctx.active.set(Some(ActiveDatum {
                                                        series: "Pie".to_string(),
                                                        label: lb.clone(),
                                                        value: vs.clone(),
                                                        crosshair_x: None,
                                                    }));
                                                },
                                            }
                                        }
                                    } else {
                                        rsx! {
                                            path {
                                                key: "slice-{pi}",
                                                d: "{d}",
                                                fill: "{color}",
                                                fill_rule: if is_full && inner_r > 0.5 { "evenodd" } else { "nonzero" },
                                                stroke: "var(--primary-color-1, #ffffff)",
                                                stroke_width: "1.5",
                                                "data-chart-slice": "{lb}",
                                                onmouseenter: move |_| {
                                                    ctx.active.set(Some(ActiveDatum {
                                                        series: "Pie".to_string(),
                                                        label: lb_h.clone(),
                                                        value: vs_h.clone(),
                                                        crosshair_x: None,
                                                    }));
                                                },
                                                onclick: move |_| {
                                                    ctx.active.set(Some(ActiveDatum {
                                                        series: "Pie".to_string(),
                                                        label: lb.clone(),
                                                        value: vs.clone(),
                                                        crosshair_x: None,
                                                    }));
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if inner_r > 18.0 {
                            {
                                let (kpi_val, kpi_lbl) = match active_datum.as_ref() {
                                    Some(d) if d.series == "Pie" => (d.value.clone(), d.label.clone()),
                                    _ => (format_tick(total), "Total".to_string()),
                                };
                                rsx! {
                                    text {
                                        x: "{cx:.1}",
                                        y: "{cy - 3.0:.1}",
                                        text_anchor: "middle",
                                        font_size: "18",
                                        font_weight: "700",
                                        fill: "currentColor",
                                        "data-chart-donut-value": "",
                                        "{kpi_val}"
                                    }
                                    text {
                                        x: "{cx:.1}",
                                        y: "{cy + 14.0:.1}",
                                        text_anchor: "middle",
                                        font_size: "11",
                                        fill: "currentColor",
                                        fill_opacity: "0.65",
                                        "data-chart-donut-label": "",
                                        "{kpi_lbl}"
                                    }
                                }
                            }
                        }
                    }
                },
                ChartKind::Candlestick => {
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
                                let lb_h = lb.clone();
                                let vs_h = vs.clone();
                                rsx! {
                                    g {
                                        key: "candle-{ci}",
                                        "data-chart-candle": "{lb}",
                                        "data-bullish": data_flag(up),
                                        onmouseenter: move |_| {
                                            ctx.active.set(Some(ActiveDatum {
                                                series: "OHLC".to_string(),
                                                label: lb_h.clone(),
                                                value: vs_h.clone(),
                                                crosshair_x: Some(cx),
                                            }));
                                        },
                                        onclick: move |_| {
                                            ctx.active.set(Some(ActiveDatum {
                                                series: "OHLC".to_string(),
                                                label: lb.clone(),
                                                value: vs.clone(),
                                                crosshair_x: Some(cx),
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
                                            rx: "1.5",
                                            fill: "{color}",
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
            }
            if let Some(cx) = crosshair_x {
                if !is_spark && kind != ChartKind::Pie {
                    line {
                        x1: "{cx:.1}",
                        y1: "{pad_t:.1}",
                        x2: "{cx:.1}",
                        y2: "{pad_t + plot_h:.1}",
                        stroke: "currentColor",
                        stroke_opacity: "0.35",
                        stroke_dasharray: "3 3",
                        stroke_width: "1",
                        "data-chart-crosshair": "",
                    }
                }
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

/// Interactive series legend that toggles series visibility on click.
#[component]
pub fn Legend(props: LegendProps) -> Element {
    let mut ctx: ChartContext = use_context();
    let series = (ctx.series)();
    let hidden = (ctx.hidden_series)();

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
                    let is_hidden = hidden.contains(&s.name);
                    let name_toggle = s.name.clone();
                    let swatch_style = format!("background: {color};");
                    rsx! {
                        div {
                            key: "legend-{idx}",
                            role: "listitem",
                            button {
                                r#type: "button",
                                aria_pressed: (!is_hidden).to_string(),
                                "data-chart-legend-item": "{s.name}",
                                "data-hidden": is_hidden.to_string(),
                                onclick: move |_| {
                                    let mut set = (ctx.hidden_series)();
                                    if !set.remove(&name_toggle) {
                                        set.insert(name_toggle.clone());
                                    }
                                    ctx.hidden_series.set(set);
                                },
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
}

/// Props for [`Tooltip`].
#[derive(Props, Clone, PartialEq)]
pub struct TooltipProps {
    /// Additional HTML attributes applied to the tooltip readout.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Live readout displaying the currently hovered or selected datum (`role="status"`).
#[component]
pub fn Tooltip(props: TooltipProps) -> Element {
    let ctx: ChartContext = use_context();
    let active = (ctx.active)();
    let series = (ctx.series)();

    let swatch_color = active.as_ref().map(|datum| {
        series
            .iter()
            .enumerate()
            .find(|(_, s)| s.name == datum.series)
            .map(|(idx, s)| {
                s.color
                    .clone()
                    .unwrap_or_else(|| DEFAULT_PALETTE[idx % DEFAULT_PALETTE.len()].to_string())
            })
            .unwrap_or_else(|| DEFAULT_PALETTE[0].to_string())
    });

    rsx! {
        div {
            role: "status",
            aria_live: "polite",
            "data-chart-tooltip": "",
            "data-active": data_flag(active.is_some()),
            ..props.attributes,
            if let Some(ref datum) = active {
                if let Some(ref color) = swatch_color {
                    span {
                        aria_hidden: "true",
                        "data-chart-tooltip-swatch": "",
                        style: "background: {color};",
                    }
                }
                span { "data-chart-tooltip-series": "", "{datum.series}" }
                span { "data-chart-tooltip-label": "", "— {datum.label}:" }
                span { "data-chart-tooltip-value": "", "{datum.value}" }
            } else {
                "Hover or select a data point to inspect"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_and_pie_geometry_are_valid() {
        assert_eq!(normalize_bounds(&[10.0, 40.0, 25.0]), (0.0, 40.0));
        assert_eq!(normalize_bounds(&[]), (0.0, 1.0));
        let path = pie_arc_path(100.0, 100.0, 50.0, 0.0, std::f64::consts::FRAC_PI_2);
        assert!(path.starts_with("M 100.00 100.00"));
        assert!(path.ends_with(" Z"));
        let donut = donut_arc_path(100.0, 100.0, 50.0, 25.0, 0.0, std::f64::consts::FRAC_PI_2);
        assert!(donut.contains("A 25.00 25.00"));
    }

    #[test]
    fn nice_ticks_and_lttb_downsample_behave_accurately() {
        let ticks = nice_ticks(0.0, 93.0, 5);
        assert!(ticks.first().copied().unwrap() <= 0.0);
        assert!(ticks.last().copied().unwrap() >= 93.0);
        assert_eq!(format_tick(1500.0), "1.5k");
        assert_eq!(format_tick(2_000_000.0), "2.0M");

        let pts: Vec<ChartPoint> = (0..100)
            .map(|i| ChartPoint::new(format!("{i}"), if i == 50 { 500.0 } else { i as f64 }))
            .collect();
        let down = lttb_downsample(&pts, 12);
        assert_eq!(down.len(), 12);
        assert_eq!(down.first().unwrap().label, "0");
        assert_eq!(down.last().unwrap().label, "99");
        assert!(down.iter().any(|p| p.value == 500.0));
    }

    #[test]
    fn renderer_auto_switches_and_smooth_path_uses_cubic_bezier() {
        assert!(!ChartRenderer::Svg.should_use_canvas(50_000, 1_500));
        assert!(ChartRenderer::Canvas.should_use_canvas(5, 1_500));
        assert!(!ChartRenderer::Auto.should_use_canvas(1_000, 1_500));
        assert!(ChartRenderer::Auto.should_use_canvas(2_000, 1_500));

        let coords = [(0.0, 10.0), (50.0, 40.0), (100.0, 20.0)];
        assert!(line_path(&coords, true).contains(" C "));
        assert!(!line_path(&coords, false).contains(" C "));
        assert_eq!(nearest_point_index(100.0, 0.0, 100.0, 5), Some(4));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn non_wasm_canvas_renderer_falls_back_to_svg() {
        #[component]
        fn Demo() -> Element {
            let series = vec![ChartSeries::new(
                "Revenue",
                vec![ChartPoint::new("Jan", 10.0), ChartPoint::new("Feb", 25.0)],
            )];
            rsx! {
                Root {
                    kind: ChartKind::Line,
                    renderer: ChartRenderer::Canvas,
                    series,
                    Canvas {}
                }
            }
        }
        let mut vdom = VirtualDom::new(Demo);
        vdom.rebuild_in_place();
        let html = dioxus_ssr::render(&vdom);
        assert!(
            html.contains(r#"data-renderer="svg""#),
            "expected SVG auto-fallback on non-wasm, got: {html}"
        );
        assert!(
            !html.contains("<canvas"),
            "expected no blank <canvas> on non-wasm, got: {html}"
        );
    }
}
