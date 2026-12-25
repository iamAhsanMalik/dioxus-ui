//! Chart component powered by [`adoreka_charts`].
//!
//! Re-exports the full [`adoreka_charts::chart`] compound API (`Root`/`Chart`, `Header`/`ChartHeader`,
//! `Title`/`ChartTitle`, `Canvas`/`ChartCanvas`, `Legend`/`ChartLegend`, `Tooltip`/`ChartTooltip`,
//! `SyncGroup`/`ChartSyncGroup`, plus all 16 chart kinds, financial indicators, and LTTB downsampling).

pub use adoreka_charts::chart::{
    export_scene_to_png_data_url, use_chart, Canvas, Canvas as ChartCanvas, ChartBrushEvent,
    ChartContext, ChartHoverEvent, ChartSelectEvent, ChartSyncContext, Header,
    Header as ChartHeader, HoverBucketState, HoverState, Legend, Legend as ChartLegend, Root,
    Root as Chart, SyncGroup, SyncGroup as ChartSyncGroup, Title, Title as ChartTitle, Tooltip,
    Tooltip as ChartTooltip,
};
pub use adoreka_charts::core::data::{
    format_number, Candle, CandleStyle, CategoricalSeries, CategoricalSeriesRef, ChartData,
    ChartKind, ChartSeries, ColumnarError, CurveKind, DataPoint, DownsampleMode, LabelSlice,
    NumericSeries, NumericSeriesRef, RendererMode, TooltipIndicator, TooltipMode, YAxisSide,
    DEFAULT_PALETTE,
};
pub use adoreka_charts::core::math::{
    bollinger_bands, candle_bollinger_bands, candle_ema, candle_sma, compute_waterfall_steps, ema,
    heikin_ashi, sma, BollingerBands, WaterfallStep, WaterfallStepKind,
};
pub use adoreka_charts::core::scene::{
    capture_brush_anchor, format_compact_number, format_timestamp_ms, parse_timestamp_ms,
    resolve_brush_anchor, should_use_canvas, to_svg_string_with_prefix, BrushAnchor, HitBucket,
    HitMode, JoinDuplicatePolicy, LinearGradientDef, Paint, PeakCallout, PlotBox, ReferenceBand,
    ReferenceLine, Scale, ScaleDomain, SceneConfig, SceneIr, SceneOp, SceneStats, SceneWarning,
    TextAlign, TextKind, TooltipAnalytics, TooltipRow, ValueFormatter, XScaleKind, YScaleKind,
    ADAPTIVE_AUTO_THRESHOLD,
};
