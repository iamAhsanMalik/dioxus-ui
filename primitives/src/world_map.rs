//! Headless, zero-`document::eval` WorldMap primitive with Flat (Equirectangular)
//! and 3D Orthographic Globe projections, SVG + HTML5 Canvas rendering (with
//! automatic SVG fallback on Blitz/SSR/Desktop), choropleth country coloring,
//! great-circle geodesic distance & bearing math, and shipment route visualization.

use std::collections::HashMap;
use std::f64::consts::PI;

use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::NamedKey;

use crate::use_unique_id;
pub use crate::world_map_data::{CountryGeometry, COUNTRIES};

const EARTH_RADIUS_KM: f64 = 6371.0088;
const DEG_TO_RAD: f64 = PI / 180.0;
const RAD_TO_DEG: f64 = 180.0 / PI;

/// Geographic coordinate in WGS84 decimal degrees.
#[derive(Clone, Debug, PartialEq)]
pub struct GeoLocation {
    /// Human-readable location or port name.
    pub name: String,
    /// Latitude in decimal degrees (`-90.0..=90.0`).
    pub lat: f64,
    /// Longitude in decimal degrees (`-180.0..=180.0`).
    pub lon: f64,
}

impl GeoLocation {
    /// Create a new geographic location.
    pub fn new(name: impl Into<String>, lat: f64, lon: f64) -> Self {
        Self {
            name: name.into(),
            lat,
            lon,
        }
    }

    /// Returns `true` when latitude and longitude are finite and within valid bounds.
    pub fn is_valid(&self) -> bool {
        self.lat.is_finite()
            && self.lon.is_finite()
            && (-90.0..=90.0).contains(&self.lat)
            && (-180.0..=180.0).contains(&self.lon)
    }
}

/// Interactive camera center and zoom level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapCamera {
    /// Center longitude in degrees (`-180.0..=180.0`).
    pub longitude: f64,
    /// Center latitude in degrees (`-85.0..=85.0`).
    pub latitude: f64,
    /// Zoom multiplier (`1.0..=8.0`).
    pub zoom: f64,
}

impl Default for MapCamera {
    fn default() -> Self {
        Self {
            longitude: 20.0,
            latitude: 16.0,
            zoom: 1.0,
        }
    }
}

/// Map projection mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorldMapProjection {
    #[default]
    /// 2D Equirectangular flat world projection.
    Flat,
    /// 3D Orthographic globe projection.
    Globe,
}

impl WorldMapProjection {
    /// Returns the `data-projection` attribute string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Globe => "globe",
        }
    }
}

/// Rendering backend (`Svg`, `Canvas`, or `Auto`).
///
/// On non-WASM targets (Desktop, Blitz, SSR), `Canvas` and `Auto` automatically
/// fall back to crisp native SVG so rendering never breaks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorldMapRenderer {
    #[default]
    /// Declarative inline SVG rendering (works everywhere including Blitz and SSR).
    Svg,
    /// HTML5 2D Canvas rendering on wasm32 with automatic SVG fallback on non-web targets.
    Canvas,
    /// Automatically picks Canvas on web/wasm32 and SVG on Blitz/Desktop/SSR.
    Auto,
}

impl WorldMapRenderer {
    /// Resolves the effective renderer name (`"svg"` or `"canvas"`) for the current target.
    pub fn resolve(self) -> &'static str {
        #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
        {
            match self {
                Self::Svg => "svg",
                Self::Canvas | Self::Auto => "canvas",
            }
        }
        #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
        {
            let _ = self;
            "svg"
        }
    }
}

/// Freight transport mode for transit-time estimation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RouteMode {
    #[default]
    /// Commercial air cargo.
    Air,
    /// Ocean container freight.
    Sea,
    /// Priority air express courier.
    Express,
}

impl RouteMode {
    /// Human-readable display label for the freight mode.
    pub fn label(self) -> &'static str {
        match self {
            Self::Air => "Air Freight",
            Self::Sea => "Sea Freight",
            Self::Express => "Express Courier",
        }
    }
}

/// A great-circle route connecting an origin and destination hub.
#[derive(Clone, Debug, PartialEq)]
pub struct MapRoute {
    /// Unique route identifier.
    pub id: String,
    /// Human-readable route label.
    pub label: String,
    /// Origin port or hub.
    pub origin: GeoLocation,
    /// Destination port or hub.
    pub destination: GeoLocation,
    /// Optional custom stroke color (falls back to theme accent).
    pub color: Option<String>,
    /// Transport mode for transit calculation and styling.
    pub mode: RouteMode,
}

impl MapRoute {
    /// Create a new great-circle route between two locations.
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        origin: GeoLocation,
        destination: GeoLocation,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            origin,
            destination,
            color: None,
            mode: RouteMode::Air,
        }
    }

    /// Set the transport mode on this route.
    pub fn with_mode(mut self, mode: RouteMode) -> Self {
        self.mode = mode;
        self
    }

    /// Set an explicit stroke color override on this route.
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// Optional theme-aware color overrides for the map.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldMapColors {
    /// Ocean background fill.
    pub ocean: String,
    /// Default landmass fill.
    pub land: String,
    /// Hovered landmass fill.
    pub land_hover: String,
    /// Country border stroke.
    pub borders: String,
    /// Latitude/longitude graticule stroke.
    pub graticule: String,
    /// Default route arc stroke.
    pub route: String,
    /// Origin marker fill.
    pub origin: String,
    /// Destination marker fill.
    pub destination: String,
    /// Selected country fill.
    pub selected: String,
    /// Map label text fill.
    pub label: String,
}

impl Default for WorldMapColors {
    fn default() -> Self {
        Self {
            ocean: "var(--primary-color-2)".into(),
            land: "var(--primary-color-5)".into(),
            land_hover: "var(--primary-color-7)".into(),
            borders: "var(--primary-color-1)".into(),
            graticule: "var(--primary-color-6)".into(),
            route: "var(--dx-accent)".into(),
            origin: "var(--secondary-success-color)".into(),
            destination: "#f43f5e".into(),
            selected: "var(--dx-accent)".into(),
            label: "var(--secondary-color-1)".into(),
        }
    }
}

/// Curated global logistics & shipping hubs.
pub fn port_presets() -> Vec<GeoLocation> {
    vec![
        GeoLocation::new("Port Klang (MY)", 3.0005, 101.3928),
        GeoLocation::new("Singapore (SG)", 1.2644, 103.8220),
        GeoLocation::new("Rotterdam (NL)", 51.9244, 4.4777),
        GeoLocation::new("Dubai Jebel Ali (AE)", 25.0112, 55.0613),
        GeoLocation::new("Shanghai (CN)", 31.2304, 121.4737),
        GeoLocation::new("Tokyo (JP)", 35.6528, 139.8395),
        GeoLocation::new("London Gateway (GB)", 51.5072, -0.1276),
        GeoLocation::new("New York / Newark (US)", 40.6895, -74.1745),
        GeoLocation::new("Los Angeles (US)", 33.7405, -118.2719),
        GeoLocation::new("Karachi Port (PK)", 24.8481, 66.9881),
        GeoLocation::new("Sydney (AU)", -33.8688, 151.2093),
        GeoLocation::new("Santos / São Paulo (BR)", -23.9608, -46.3336),
    ]
}

/// Returns all sorted Natural Earth country names bundled with `WorldMap`.
pub fn country_names() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = COUNTRIES.iter().map(|c| c.name).collect();
    names.sort_unstable();
    names
}

/// Looks up the approximate centroid of a bundled country by name.
pub fn country_center(name: &str) -> Option<GeoLocation> {
    COUNTRIES
        .iter()
        .find(|c| c.name == name)
        .map(|c| GeoLocation {
            name: c.name.to_string(),
            lat: c.centroid_lat,
            lon: c.centroid_lon,
        })
}

/// Great-circle Haversine distance in kilometers (`EARTH_RADIUS_KM = 6371.0088`).
pub fn distance_km(a: &GeoLocation, b: &GeoLocation) -> f64 {
    if !a.is_valid() || !b.is_valid() {
        return f64::NAN;
    }
    let lat1 = a.lat * DEG_TO_RAD;
    let lat2 = b.lat * DEG_TO_RAD;
    let dlat = (b.lat - a.lat) * DEG_TO_RAD;
    let dlon = (b.lon - a.lon) * DEG_TO_RAD;

    let sin_lat = (dlat * 0.5).sin();
    let sin_lon = (dlon * 0.5).sin();
    let h = (sin_lat * sin_lat) + lat1.cos() * lat2.cos() * (sin_lon * sin_lon);
    let c = 2.0 * h.clamp(0.0, 1.0).sqrt().asin();
    EARTH_RADIUS_KM * c
}

/// Great-circle distance in statute miles.
pub fn distance_miles(a: &GeoLocation, b: &GeoLocation) -> f64 {
    distance_km(a, b) * 0.6213711922
}

/// Great-circle distance in nautical miles (aviation & maritime standard).
pub fn distance_nautical_miles(a: &GeoLocation, b: &GeoLocation) -> f64 {
    distance_km(a, b) * 0.5399568035
}

/// Initial forward azimuth (compass bearing in degrees `0.0..360.0`).
pub fn initial_bearing_deg(a: &GeoLocation, b: &GeoLocation) -> f64 {
    if !a.is_valid() || !b.is_valid() {
        return f64::NAN;
    }
    let lat1 = a.lat * DEG_TO_RAD;
    let lat2 = b.lat * DEG_TO_RAD;
    let dlon = (b.lon - a.lon) * DEG_TO_RAD;
    let y = dlon.sin() * lat2.cos();
    let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * dlon.cos();
    (y.atan2(x) * RAD_TO_DEG + 360.0) % 360.0
}

/// Converts a bearing in degrees into an 8-point compass direction.
pub fn compass_direction(deg: f64) -> &'static str {
    if !deg.is_finite() {
        return "—";
    }
    let idx = (((deg + 22.5) % 360.0) / 45.0).floor() as usize;
    const DIRS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    DIRS[idx % 8]
}

/// Estimates logistics transit time in hours from great-circle distance and transport mode.
pub fn estimated_transit_hours(km: f64, mode: RouteMode) -> f64 {
    if !km.is_finite() || km <= 0.0 {
        return 0.0;
    }
    match mode {
        RouteMode::Air => (km / 820.0) + 6.0,
        RouteMode::Express => (km / 880.0) + 3.0,
        RouteMode::Sea => ((km * 1.28) / 37.0) + 24.0,
    }
}

/// Spherical linear interpolation (SLERP) points along the great circle between `a` and `b`.
pub fn great_circle_points(a: &GeoLocation, b: &GeoLocation, steps: usize) -> Vec<(f64, f64)> {
    if !a.is_valid() || !b.is_valid() {
        return Vec::new();
    }
    let steps = steps.max(2);
    let to_xyz = |lat_deg: f64, lon_deg: f64| -> (f64, f64, f64) {
        let lat = lat_deg * DEG_TO_RAD;
        let lon = lon_deg * DEG_TO_RAD;
        (lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin())
    };
    let (x1, y1, z1) = to_xyz(a.lat, a.lon);
    let (x2, y2, z2) = to_xyz(b.lat, b.lon);
    let dot = (x1 * x2 + y1 * y2 + z1 * z2).clamp(-1.0, 1.0);
    let omega = dot.acos();

    let mut out = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let (x, y, z) = if omega.abs() < 1e-6 {
            (x1 + (x2 - x1) * t, y1 + (y2 - y1) * t, z1 + (z2 - z1) * t)
        } else {
            let sin_o = omega.sin();
            let s1 = ((1.0 - t) * omega).sin() / sin_o;
            let s2 = (t * omega).sin() / sin_o;
            (s1 * x1 + s2 * x2, s1 * y1 + s2 * y2, s1 * z1 + s2 * z2)
        };
        let norm = (x * x + y * y + z * z).sqrt().max(1e-12);
        let lat = (z / norm).clamp(-1.0, 1.0).asin() * RAD_TO_DEG;
        let lon = y.atan2(x) * RAD_TO_DEG;
        out.push((lon, lat));
    }
    out
}

fn normalize_lon(lon: f64) -> f64 {
    ((lon + 540.0) % 360.0) - 180.0
}

fn globe_radius(width: f64, height: f64, zoom: f64) -> f64 {
    (width.min(height) * 0.45) * zoom.clamp(0.6, 3.0)
}

/// Projects `(lon, lat)` degrees onto `(x, y)` viewport pixels.
/// Returns `None` if clipped behind the globe horizon.
fn project_point(
    lon: f64,
    lat: f64,
    projection: WorldMapProjection,
    camera: MapCamera,
    width: f64,
    height: f64,
) -> Option<(f64, f64)> {
    match projection {
        WorldMapProjection::Flat => {
            let zoom = camera.zoom.clamp(0.6, 3.0);
            let scale = (width / 360.0).min(height / 180.0) * zoom;
            let dlon = normalize_lon(lon - camera.longitude);
            let dlat = lat - camera.latitude * 0.35;
            let x = width * 0.5 + dlon * scale;
            let y = height * 0.5 - dlat * scale;
            Some((x, y))
        }
        WorldMapProjection::Globe => {
            let r = globe_radius(width, height, camera.zoom);
            let lam = lon * DEG_TO_RAD;
            let phi = lat * DEG_TO_RAD;
            let lam0 = camera.longitude * DEG_TO_RAD;
            let phi0 = camera.latitude * DEG_TO_RAD;
            let dlam = lam - lam0;
            let cos_c = phi0.sin() * phi.sin() + phi0.cos() * phi.cos() * dlam.cos();
            if cos_c < -0.02 {
                return None;
            }
            let x = width * 0.5 + r * phi.cos() * dlam.sin();
            let y =
                height * 0.5 - r * (phi0.cos() * phi.sin() - phi0.sin() * phi.cos() * dlam.cos());
            Some((x, y))
        }
    }
}

fn build_ring_path(
    ring: &[(f32, f32)],
    projection: WorldMapProjection,
    camera: MapCamera,
    width: f64,
    height: f64,
) -> String {
    let mut d = String::new();
    let mut prev: Option<(f64, f64, f64)> = None;
    let jump_limit = match projection {
        WorldMapProjection::Flat => width * 0.38,
        WorldMapProjection::Globe => globe_radius(width, height, camera.zoom) * 0.85,
    };

    for &(lon, lat) in ring {
        let dlon = normalize_lon(lon as f64 - camera.longitude);
        if let Some((x, y)) =
            project_point(lon as f64, lat as f64, projection, camera, width, height)
        {
            let move_cmd = match prev {
                None => true,
                Some((prev_dlon, px, py)) => {
                    (projection == WorldMapProjection::Flat && (dlon - prev_dlon).abs() > 180.0)
                        || (x - px).hypot(y - py) > jump_limit
                }
            };
            if move_cmd {
                d.push_str(&format!("M{x:.1},{y:.1}"));
            } else {
                d.push_str(&format!("L{x:.1},{y:.1}"));
            }
            prev = Some((dlon, x, y));
        } else {
            prev = None;
        }
    }
    if !d.is_empty() && projection == WorldMapProjection::Flat {
        d.push('Z');
    }
    d
}

fn build_polyline_path(
    pts: &[(f64, f64)],
    projection: WorldMapProjection,
    camera: MapCamera,
    width: f64,
    height: f64,
) -> String {
    let mut d = String::new();
    let mut prev: Option<(f64, f64, f64)> = None;
    let jump_limit = match projection {
        WorldMapProjection::Flat => width * 0.35,
        WorldMapProjection::Globe => globe_radius(width, height, camera.zoom) * 0.7,
    };

    for &(lon, lat) in pts {
        let dlon = normalize_lon(lon - camera.longitude);
        if let Some((x, y)) = project_point(lon, lat, projection, camera, width, height) {
            let move_cmd = match prev {
                None => true,
                Some((prev_dlon, px, py)) => {
                    (projection == WorldMapProjection::Flat && (dlon - prev_dlon).abs() > 180.0)
                        || (x - px).hypot(y - py) > jump_limit
                }
            };
            if move_cmd {
                d.push_str(&format!("M{x:.1},{y:.1}"));
            } else {
                d.push_str(&format!("L{x:.1},{y:.1}"));
            }
            prev = Some((dlon, x, y));
        } else {
            prev = None;
        }
    }
    d
}

fn build_graticule_path(
    projection: WorldMapProjection,
    camera: MapCamera,
    width: f64,
    height: f64,
) -> String {
    let mut d = String::new();
    // Parallels every 30 degrees
    for lat in [-60, -30, 0, 30, 60] {
        let mut pts = Vec::with_capacity(73);
        for lon in (-180..=180).step_by(5) {
            pts.push((lon as f64, lat as f64));
        }
        d.push_str(&build_polyline_path(
            &pts, projection, camera, width, height,
        ));
    }
    // Meridians every 30 degrees
    for lon in (-150..=180).step_by(30) {
        let mut pts = Vec::with_capacity(37);
        for lat in (-85..=85).step_by(5) {
            pts.push((lon as f64, lat as f64));
        }
        d.push_str(&build_polyline_path(
            &pts, projection, camera, width, height,
        ));
    }
    d
}

/// Computes a choropleth tint color for a normalized `0.0..=1.0` ratio.
fn choropleth_fill(t: f64) -> String {
    if !t.is_finite() {
        return "#94a3b8".to_string();
    }
    let t = t.clamp(0.0, 1.0);
    // Interpolate from soft slate-blue (#94a3b8) toward vibrant indigo/accent (#4f46e5)
    let r = (148.0 + (79.0 - 148.0) * t).round() as u8;
    let g = (163.0 + (70.0 - 163.0) * t).round() as u8;
    let b = (184.0 + (229.0 - 184.0) * t).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Shared reactive state provided by [`Root`] to [`Header`], [`Canvas`], [`Legend`], and [`Tooltip`].
#[derive(Clone, Copy)]
pub struct WorldMapContext {
    /// Active map projection.
    pub projection: ReadSignal<WorldMapProjection>,
    /// Active rendering backend.
    pub renderer: ReadSignal<WorldMapRenderer>,
    /// Reactive camera state (longitude, latitude, zoom).
    pub camera: Signal<MapCamera>,
    /// Logical viewport width in pixels.
    pub width: f64,
    /// Logical viewport height in pixels.
    pub height: f64,
    /// Active great-circle shipment routes.
    pub routes: ReadSignal<Vec<MapRoute>>,
    /// Choropleth metric values keyed by Natural Earth country name.
    pub country_values: ReadSignal<HashMap<String, f64>>,
    /// Currently selected country name.
    pub selected_country: ReadSignal<Option<String>>,
    /// Currently hovered country name.
    pub hovered_country: Signal<Option<String>>,
    /// Active color palette tokens.
    pub colors: ReadSignal<WorldMapColors>,
    /// Whether to draw graticule grid lines.
    pub show_graticule: bool,
    /// Whether to draw country border strokes.
    pub show_borders: bool,
    /// Whether pointer drag, wheel zoom, and keyboard navigation are enabled.
    pub interactive: bool,
    /// Callback fired when a country is clicked.
    pub on_country_click: Option<EventHandler<String>>,
    /// Callback fired when the camera changes.
    pub on_camera_change: Option<EventHandler<MapCamera>>,
    /// Unique DOM element ID for the HTML5 canvas.
    pub canvas_id: Signal<String>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Projection (`Flat` or `Globe`).
    #[props(default)]
    pub projection: ReadSignal<WorldMapProjection>,
    /// Renderer (`Svg`, `Canvas`, or `Auto`).
    #[props(default)]
    pub renderer: ReadSignal<WorldMapRenderer>,
    /// Initial camera center & zoom.
    #[props(default)]
    pub default_camera: MapCamera,
    /// Optional controlled camera override.
    #[props(default)]
    pub camera: Option<ReadSignal<MapCamera>>,
    /// Logical SVG/Canvas width in pixels.
    #[props(default = 860.0)]
    pub width: f64,
    /// Logical SVG/Canvas height in pixels.
    #[props(default = 460.0)]
    pub height: f64,
    /// Great-circle routes to render with origin/destination markers.
    #[props(default)]
    pub routes: ReadSignal<Vec<MapRoute>>,
    /// Optional choropleth metric per country name (must match `country_names()`).
    #[props(default)]
    pub country_values: ReadSignal<HashMap<String, f64>>,
    /// Currently highlighted country name.
    #[props(default)]
    pub selected_country: ReadSignal<Option<String>>,
    /// Theme-aware color tokens.
    #[props(default)]
    pub colors: ReadSignal<WorldMapColors>,
    /// Render latitude/longitude graticule lines.
    #[props(default = true)]
    pub show_graticule: bool,
    /// Render country border strokes.
    #[props(default = true)]
    pub show_borders: bool,
    /// Enable drag pan/rotate, wheel zoom, and keyboard controls.
    #[props(default = true)]
    pub interactive: bool,
    /// Callback fired when a country is clicked.
    #[props(default)]
    pub on_country_click: Option<EventHandler<String>>,
    /// Callback fired when camera pans/zooms.
    #[props(default)]
    pub on_camera_change: Option<EventHandler<MapCamera>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child elements.
    pub children: Element,
}

/// Root provider for `WorldMap`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let uid = use_unique_id();
    let canvas_id = use_signal(move || format!("dx-world-map-canvas-{}", uid()));
    let mut camera = use_signal(|| props.default_camera);
    let hovered_country = use_signal(|| None::<String>);

    if let Some(controlled) = props.camera {
        let next = controlled();
        if camera() != next {
            camera.set(next);
        }
    }

    use_context_provider(|| WorldMapContext {
        projection: props.projection,
        renderer: props.renderer,
        camera,
        width: if props.width.is_finite() {
            props.width.clamp(100.0, 8192.0)
        } else {
            800.0
        },
        height: if props.height.is_finite() {
            props.height.clamp(80.0, 8192.0)
        } else {
            420.0
        },
        routes: props.routes,
        country_values: props.country_values,
        selected_country: props.selected_country,
        hovered_country,
        colors: props.colors,
        show_graticule: props.show_graticule,
        show_borders: props.show_borders,
        interactive: props.interactive,
        on_country_click: props.on_country_click,
        on_camera_change: props.on_camera_change,
        canvas_id,
    });

    rsx! {
        figure {
            "data-world-map-root": "true",
            "data-projection": (props.projection)().as_str(),
            "data-renderer": (props.renderer)().resolve(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child elements.
    pub children: Element,
}

/// Header slot for the world map.
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! {
        div {
            "data-world-map-header": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child elements.
    pub children: Element,
}

/// Title slot for the world map.
#[component]
pub fn Title(props: TitleProps) -> Element {
    rsx! {
        figcaption {
            "data-world-map-title": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Canvas`].
#[derive(Props, Clone, PartialEq)]
pub struct CanvasProps {
    /// Accessible label for the map surface.
    #[props(default = "Interactive world map".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn resolve_css_color(el: &web_sys::Element, raw: &str, fallback: &str) -> String {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed
        .strip_prefix("var(")
        .and_then(|s| s.strip_suffix(')'))
    {
        let var_name = inner.split(',').next().unwrap_or(inner).trim();
        if let Some(win) = web_sys::window() {
            if let Ok(Some(style)) = win.get_computed_style(el) {
                if let Ok(val) = style.get_property_value(var_name) {
                    let v = val.trim();
                    if !v.is_empty() {
                        return v.to_string();
                    }
                }
            }
        }
        return fallback.to_string();
    }
    trimmed.to_string()
}

/// Computes visible, non-overlapping real Natural Earth country labels for the current camera.
/// Returns `(country_name, x, y, is_highlighted)` tuples.
fn compute_visible_country_labels(
    projection: WorldMapProjection,
    camera: &MapCamera,
    width: f64,
    height: f64,
    values: &HashMap<String, f64>,
    selected: Option<&str>,
    hovered: Option<&str>,
) -> Vec<(&'static str, f64, f64, bool)> {
    let show_all_zoom = camera.zoom >= 1.15;
    let mut candidates: Vec<(i32, &'static str, f64, f64, bool)> = Vec::new();

    for country in COUNTRIES {
        let is_selected = selected == Some(country.name);
        let is_hovered = hovered == Some(country.name);
        let highlighted = is_selected || is_hovered;
        if !show_all_zoom && !highlighted {
            continue;
        }
        let Some((x, y)) = project_point(
            country.centroid_lon,
            country.centroid_lat,
            projection,
            *camera,
            width,
            height,
        ) else {
            continue;
        };
        if x < 24.0 || x > width - 24.0 || y < 16.0 || y > height - 16.0 {
            continue;
        }
        let vertex_weight: i32 = country.rings.iter().map(|r| r.len() as i32).sum();
        let priority = if highlighted {
            100_000
        } else if values.contains_key(country.name) {
            50_000 + vertex_weight
        } else {
            vertex_weight
        };
        candidates.push((priority, country.name, x, y, highlighted));
    }

    candidates.sort_by_key(|a| std::cmp::Reverse(a.0));

    let min_dx = if camera.zoom >= 3.0 {
        44.0
    } else if camera.zoom >= 2.0 {
        56.0
    } else {
        72.0
    };
    let min_dy = if camera.zoom >= 3.0 { 13.0 } else { 16.0 };
    let max_labels = if camera.zoom >= 3.0 {
        70
    } else if camera.zoom >= 2.0 {
        42
    } else {
        24
    };

    let mut placed: Vec<(&'static str, f64, f64, bool)> = Vec::new();
    for (_, name, x, y, highlighted) in candidates {
        if placed.len() >= max_labels && !highlighted {
            continue;
        }
        let overlaps = placed
            .iter()
            .any(|(_, px, py, _)| (x - *px).abs() < min_dx && (y - *py).abs() < min_dy);
        if !overlaps || highlighted {
            placed.push((name, x, y, highlighted));
        }
    }
    placed
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn draw_world_map_canvas(ctx: &WorldMapContext) {
    use wasm_bindgen::JsCast;

    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };
    let cid = (ctx.canvas_id)();
    let Some(el) = doc.get_element_by_id(&cid) else {
        return;
    };
    let Ok(canvas) = el.clone().dyn_into::<web_sys::HtmlCanvasElement>() else {
        return;
    };
    let Ok(Some(raw_ctx)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(c2d) = raw_ctx.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
        return;
    };

    let dpr = win.device_pixel_ratio().clamp(1.0, 2.0);
    let w = ctx.width;
    let h = ctx.height;
    canvas.set_width((w * dpr) as u32);
    canvas.set_height((h * dpr) as u32);
    let _ = c2d.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);

    let projection = (ctx.projection)();
    let camera = (ctx.camera)();
    let palette = (ctx.colors)();
    let routes = (ctx.routes)();
    let values = (ctx.country_values)();
    let selected = (ctx.selected_country)();
    let hovered = (ctx.hovered_country)();
    let max_val = values
        .values()
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .fold(0.0f64, f64::max);

    let ocean = resolve_css_color(&el, &palette.ocean, "#161922");
    let land = resolve_css_color(&el, &palette.land, "#2c3344");
    let borders = resolve_css_color(&el, &palette.borders, "#0f1117");
    let graticule = resolve_css_color(&el, &palette.graticule, "#333c4e");
    let route_col = resolve_css_color(&el, &palette.route, "#5e6ad2");
    let origin_col = resolve_css_color(&el, &palette.origin, "#10b981");
    let dest_col = resolve_css_color(&el, &palette.destination, "#f43f5e");
    let sel_col = resolve_css_color(&el, &palette.selected, "#5e6ad2");
    let label_col = resolve_css_color(&el, &palette.label, "#f1f5f9");

    c2d.clear_rect(0.0, 0.0, w, h);

    // Ocean backdrop
    c2d.save();
    c2d.set_fill_style_str(&ocean);
    match projection {
        WorldMapProjection::Flat => {
            c2d.fill_rect(0.0, 0.0, w, h);
        }
        WorldMapProjection::Globe => {
            let r = globe_radius(w, h, camera.zoom);
            c2d.begin_path();
            let _ = c2d.arc(w * 0.5, h * 0.5, r, 0.0, PI * 2.0);
            c2d.fill();
            c2d.set_stroke_style_str(&graticule);
            c2d.set_line_width(1.2);
            c2d.stroke();
            c2d.clip();
        }
    }

    // Graticule
    if ctx.show_graticule {
        c2d.set_stroke_style_str(&graticule);
        c2d.set_line_width(0.6);
        c2d.set_global_alpha(0.55);
        let jump_limit = match projection {
            WorldMapProjection::Flat => w * 0.35,
            WorldMapProjection::Globe => globe_radius(w, h, camera.zoom) * 0.7,
        };
        let stroke_curve = |pts: &[(f64, f64)]| {
            c2d.begin_path();
            let mut prev: Option<(f64, f64, f64)> = None;
            for &(lon, lat) in pts {
                let dlon = normalize_lon(lon - camera.longitude);
                if let Some((x, y)) = project_point(lon, lat, projection, camera, w, h) {
                    if prev.is_none_or(|(prev_dlon, px, py)| {
                        (projection == WorldMapProjection::Flat && (dlon - prev_dlon).abs() > 180.0)
                            || (x - px).hypot(y - py) > jump_limit
                    }) {
                        c2d.move_to(x, y);
                    } else {
                        c2d.line_to(x, y);
                    }
                    prev = Some((dlon, x, y));
                } else {
                    prev = None;
                }
            }
            c2d.stroke();
        };
        for lat in [-60, -30, 0, 30, 60] {
            let pts: Vec<(f64, f64)> = (-180..=180)
                .step_by(6)
                .map(|lo| (lo as f64, lat as f64))
                .collect();
            stroke_curve(&pts);
        }
        for lon in (-150..=180).step_by(30) {
            let pts: Vec<(f64, f64)> = (-85..=85)
                .step_by(6)
                .map(|la| (lon as f64, la as f64))
                .collect();
            stroke_curve(&pts);
        }
        c2d.set_global_alpha(1.0);
    }

    // Countries
    let jump_limit = match projection {
        WorldMapProjection::Flat => w * 0.38,
        WorldMapProjection::Globe => globe_radius(w, h, camera.zoom) * 0.85,
    };
    c2d.set_stroke_style_str(&borders);
    c2d.set_line_width(0.6);

    for country in COUNTRIES {
        let fill = if selected.as_deref() == Some(country.name) {
            sel_col.clone()
        } else if let Some(&v) = values.get(country.name) {
            if max_val > 0.0 {
                choropleth_fill(v / max_val)
            } else {
                land.clone()
            }
        } else {
            land.clone()
        };
        c2d.set_fill_style_str(&fill);
        c2d.begin_path();
        for ring in country.rings {
            let mut prev: Option<(f64, f64, f64)> = None;
            for &(lon, lat) in *ring {
                let dlon = normalize_lon(lon as f64 - camera.longitude);
                if let Some((x, y)) =
                    project_point(lon as f64, lat as f64, projection, camera, w, h)
                {
                    if prev.is_none_or(|(prev_dlon, px, py)| {
                        (projection == WorldMapProjection::Flat && (dlon - prev_dlon).abs() > 180.0)
                            || (x - px).hypot(y - py) > jump_limit
                    }) {
                        c2d.move_to(x, y);
                    } else {
                        c2d.line_to(x, y);
                    }
                    prev = Some((dlon, x, y));
                } else {
                    prev = None;
                }
            }
            if projection == WorldMapProjection::Flat {
                c2d.close_path();
            }
        }
        c2d.fill();
        if ctx.show_borders {
            c2d.stroke();
        }
    }

    // Zoom-adaptive real Natural Earth country labels
    let country_labels = compute_visible_country_labels(
        projection,
        &camera,
        w,
        h,
        &values,
        selected.as_deref(),
        hovered.as_deref(),
    );
    if !country_labels.is_empty() {
        c2d.set_text_align("center");
        c2d.set_text_baseline("middle");
        for (name, lx, ly, highlighted) in &country_labels {
            let font = if *highlighted {
                "600 10.5px system-ui, sans-serif"
            } else {
                "500 9.5px system-ui, sans-serif"
            };
            c2d.set_font(font);
            c2d.set_global_alpha(if *highlighted { 0.96 } else { 0.78 });
            c2d.set_stroke_style_str(&ocean);
            c2d.set_line_width(2.6);
            let _ = c2d.stroke_text(name, *lx, *ly);
            c2d.set_fill_style_str(&label_col);
            let _ = c2d.fill_text(name, *lx, *ly);
        }
        c2d.set_global_alpha(1.0);
        c2d.set_text_align("start");
        c2d.set_text_baseline("alphabetic");
    }

    // Routes + markers
    for route in &routes {
        let pts = great_circle_points(&route.origin, &route.destination, 72);
        let col = route
            .color
            .as_deref()
            .map(|c| resolve_css_color(&el, c, &route_col))
            .unwrap_or_else(|| route_col.clone());

        c2d.set_stroke_style_str(&col);
        c2d.set_line_width(2.5);
        c2d.begin_path();
        let mut prev: Option<(f64, f64, f64)> = None;
        for &(lon, lat) in &pts {
            let dlon = normalize_lon(lon - camera.longitude);
            if let Some((x, y)) = project_point(lon, lat, projection, camera, w, h) {
                if prev.is_none_or(|(prev_dlon, px, py)| {
                    (projection == WorldMapProjection::Flat && (dlon - prev_dlon).abs() > 180.0)
                        || (x - px).hypot(y - py) > jump_limit
                }) {
                    c2d.move_to(x, y);
                } else {
                    c2d.line_to(x, y);
                }
                prev = Some((dlon, x, y));
            } else {
                prev = None;
            }
        }
        c2d.stroke();

        // Draw origin & destination markers
        for (loc, mcol) in [
            (&route.origin, &origin_col),
            (&route.destination, &dest_col),
        ] {
            if let Some((mx, my)) = project_point(loc.lon, loc.lat, projection, camera, w, h) {
                c2d.set_fill_style_str(mcol);
                c2d.set_global_alpha(0.22);
                c2d.begin_path();
                let _ = c2d.arc(mx, my, 10.0, 0.0, PI * 2.0);
                c2d.fill();
                c2d.set_global_alpha(1.0);
                c2d.begin_path();
                let _ = c2d.arc(mx, my, 4.5, 0.0, PI * 2.0);
                c2d.fill();
                c2d.set_stroke_style_str("#ffffff");
                c2d.set_line_width(1.5);
                c2d.stroke();

                c2d.set_fill_style_str(&label_col);
                c2d.set_font("600 11px system-ui, sans-serif");
                let _ = c2d.fill_text(&loc.name, mx + 9.0, my - 8.0);
            }
        }
    }

    c2d.restore();
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn draw_world_map_canvas(_ctx: &WorldMapContext) {}

/// Renders the interactive SVG or HTML5 `<canvas>` map surface.
#[component]
pub fn Canvas(props: CanvasProps) -> Element {
    let mut ctx = use_context::<WorldMapContext>();
    let mut drag_start = use_signal(|| None::<(f64, f64, MapCamera)>);

    let projection = (ctx.projection)();
    let renderer_name = (ctx.renderer)().resolve();
    let camera = (ctx.camera)();
    let palette = (ctx.colors)();
    let routes = (ctx.routes)();
    let values = (ctx.country_values)();
    let selected = (ctx.selected_country)();
    let hovered = (ctx.hovered_country)();
    let w = ctx.width;
    let h = ctx.height;

    let max_val = values
        .values()
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .fold(0.0f64, f64::max);

    use_effect(move || {
        // Subscribe to reactive state so canvas redraws on every camera/mode/route/selection change
        let _ = (ctx.projection)();
        let _ = (ctx.camera)();
        let _ = (ctx.routes)();
        let _ = (ctx.country_values)();
        let _ = (ctx.selected_country)();
        let _ = (ctx.hovered_country)();
        let _ = (ctx.colors)();
        if (ctx.renderer)().resolve() == "canvas" {
            draw_world_map_canvas(&ctx);
        }
    });

    let mut update_camera = move |next: MapCamera| {
        ctx.camera.set(next);
        if let Some(cb) = ctx.on_camera_change {
            cb.call(next);
        }
    };

    let on_pointer_down = move |e: Event<PointerData>| {
        if !ctx.interactive {
            return;
        }
        let coords = e.client_coordinates();
        drag_start.set(Some((coords.x, coords.y, (ctx.camera)())));
    };

    let on_pointer_move = move |e: Event<PointerData>| {
        if !ctx.interactive {
            return;
        }
        if let Some((sx, sy, base)) = drag_start() {
            let coords = e.client_coordinates();
            let dx = coords.x - sx;
            let dy = coords.y - sy;
            if dx.hypot(dy) < 2.0 {
                return;
            }
            let deg_per_px = 0.28 / base.zoom.clamp(0.6, 3.0);
            let next = MapCamera {
                longitude: normalize_lon(base.longitude - dx * deg_per_px),
                latitude: (base.latitude + dy * deg_per_px).clamp(-80.0, 80.0),
                zoom: base.zoom,
            };
            update_camera(next);
        }
    };

    let on_pointer_up = move |_: Event<PointerData>| {
        drag_start.set(None);
    };

    let on_wheel = move |e: Event<WheelData>| {
        if !ctx.interactive {
            return;
        }
        e.prevent_default();
        let dy = e.delta().strip_units().y;
        let factor = if dy > 0.0 { 0.92 } else { 1.09 };
        let cur = (ctx.camera)();
        update_camera(MapCamera {
            zoom: (cur.zoom * factor).clamp(0.6, 3.0),
            ..cur
        });
    };

    let on_key_down = move |e: Event<KeyboardData>| {
        if !ctx.interactive {
            return;
        }
        let cur = (ctx.camera)();
        let step = 12.0 / cur.zoom.clamp(0.6, 3.0);
        let next = match e.key() {
            Key::Named(NamedKey::ArrowLeft) => MapCamera {
                longitude: normalize_lon(cur.longitude - step),
                ..cur
            },
            Key::Named(NamedKey::ArrowRight) => MapCamera {
                longitude: normalize_lon(cur.longitude + step),
                ..cur
            },
            Key::Named(NamedKey::ArrowUp) => MapCamera {
                latitude: (cur.latitude + step).clamp(-80.0, 80.0),
                ..cur
            },
            Key::Named(NamedKey::ArrowDown) => MapCamera {
                latitude: (cur.latitude - step).clamp(-80.0, 80.0),
                ..cur
            },
            Key::Named(NamedKey::Home) => MapCamera::default(),
            Key::Character(ref ch) if ch == "+" || ch == "=" => MapCamera {
                zoom: (cur.zoom * 1.15).clamp(0.6, 3.0),
                ..cur
            },
            Key::Character(ref ch) if ch == "-" => MapCamera {
                zoom: (cur.zoom * 0.87).clamp(0.6, 3.0),
                ..cur
            },
            _ => return,
        };
        e.prevent_default();
        update_camera(next);
    };

    if renderer_name == "canvas" {
        let cid = (ctx.canvas_id)();
        return rsx! {
            canvas {
                id: "{cid}",
                "data-world-map-canvas": "true",
                "data-renderer": "canvas",
                "data-projection": projection.as_str(),
                role: "img",
                "aria-label": "{props.aria_label}",
                tabindex: if ctx.interactive { "0" } else { "-1" },
                width: "{w}",
                height: "{h}",
                onpointerdown: on_pointer_down,
                onpointermove: on_pointer_move,
                onpointerup: on_pointer_up,
                onpointerleave: on_pointer_up,
                onwheel: on_wheel,
                onkeydown: on_key_down,
                ..props.attributes,
            }
        };
    }

    let grat_d = if ctx.show_graticule {
        build_graticule_path(projection, camera, w, h)
    } else {
        String::new()
    };

    let radius = globe_radius(w, h, camera.zoom);

    rsx! {
        svg {
            "data-world-map-canvas": "true",
            "data-renderer": "svg",
            "data-projection": projection.as_str(),
            role: "img",
            "aria-label": "{props.aria_label}",
            tabindex: if ctx.interactive { "0" } else { "-1" },
            view_box: "0 0 {w} {h}",
            onpointerdown: on_pointer_down,
            onpointermove: on_pointer_move,
            onpointerup: on_pointer_up,
            onpointerleave: on_pointer_up,
            onwheel: on_wheel,
            onkeydown: on_key_down,
            ..props.attributes,

            // Ocean backdrop
            if projection == WorldMapProjection::Globe {
                circle {
                    cx: "{w * 0.5}",
                    cy: "{h * 0.5}",
                    r: "{radius:.2}",
                    fill: "{palette.ocean}",
                    stroke: "{palette.graticule}",
                    stroke_width: "1.2",
                }
            } else {
                rect {
                    x: "0",
                    y: "0",
                    width: "{w}",
                    height: "{h}",
                    rx: "10",
                    fill: "{palette.ocean}",
                }
            }

            // Graticule
            if ctx.show_graticule && !grat_d.is_empty() {
                path {
                    d: "{grat_d}",
                    fill: "none",
                    stroke: "{palette.graticule}",
                    stroke_width: "0.65",
                    opacity: "0.55",
                    pointer_events: "none",
                }
            }

            // Country polygons
            for country in COUNTRIES.iter() {
                {
                    let mut path_d = String::new();
                    for ring in country.rings {
                        let seg = build_ring_path(ring, projection, camera, w, h);
                        if !seg.is_empty() {
                            path_d.push_str(&seg);
                        }
                    }
                    if path_d.is_empty() {
                        rsx! {}
                    } else {
                        let cname = country.name;
                        let is_selected = selected.as_deref() == Some(cname);
                        let is_hovered = hovered.as_deref() == Some(cname);
                        let fill = if is_selected {
                            palette.selected.clone()
                        } else if is_hovered {
                            palette.land_hover.clone()
                        } else if let Some(&v) = values.get(cname) {
                            if max_val > 0.0 {
                                choropleth_fill(v / max_val)
                            } else {
                                palette.land.clone()
                            }
                        } else {
                            palette.land.clone()
                        };
                        let stroke = if ctx.show_borders {
                            palette.borders.as_str()
                        } else {
                            "none"
                        };
                        rsx! {
                            path {
                                key: "{cname}",
                                "data-country": "{cname}",
                                d: "{path_d}",
                                fill: "{fill}",
                                stroke: "{stroke}",
                                stroke_width: "0.55",
                                onmouseenter: move |_| {
                                    ctx.hovered_country.set(Some(cname.to_string()));
                                },
                                onmouseleave: move |_| {
                                    if (ctx.hovered_country)().as_deref() == Some(cname) {
                                        ctx.hovered_country.set(None);
                                    }
                                },
                                onclick: move |_| {
                                    if let Some(cb) = ctx.on_country_click {
                                        cb.call(cname.to_string());
                                    }
                                },
                                title { "{cname}" }
                            }
                        }
                    }
                }
            }

            // Zoom-adaptive real Natural Earth country labels
            {
                let country_labels = compute_visible_country_labels(
                    projection,
                    &camera,
                    w,
                    h,
                    &values,
                    selected.as_deref(),
                    hovered.as_deref(),
                );
                rsx! {
                    if !country_labels.is_empty() {
                        g { "data-world-map-labels": "", pointer_events: "none",
                            for (name, lx, ly, highlighted) in country_labels {
                                text {
                                    x: "{lx:.1}",
                                    y: "{ly:.1}",
                                    text_anchor: "middle",
                                    dominant_baseline: "central",
                                    fill: "{palette.label}",
                                    stroke: "{palette.ocean}",
                                    stroke_width: "2.4",
                                    paint_order: "stroke",
                                    opacity: if highlighted { "0.96" } else { "0.78" },
                                    font_size: if highlighted { "10.5" } else { "9.5" },
                                    font_weight: if highlighted { "600" } else { "500" },
                                    "{name}"
                                }
                            }
                        }
                    }
                }
            }

            // Great-circle routes & markers
            for route in routes.iter() {
                {
                    let gc_pts = great_circle_points(&route.origin, &route.destination, 72);
                    let route_d = build_polyline_path(&gc_pts, projection, camera, w, h);
                    let route_col = route.color.clone().unwrap_or_else(|| palette.route.clone());
                    let orig_pt = project_point(route.origin.lon, route.origin.lat, projection, camera, w, h);
                    let dest_pt = project_point(route.destination.lon, route.destination.lat, projection, camera, w, h);
                    rsx! {
                        g { key: "{route.id}", "data-world-map-route": "{route.id}",
                            if !route_d.is_empty() {
                                path {
                                    d: "{route_d}",
                                    fill: "none",
                                    stroke: "{route_col}",
                                    stroke_width: "2.5",
                                    stroke_linecap: "round",
                                    stroke_dasharray: "7 5",
                                    pointer_events: "none",
                                }
                            }
                            if let Some((ox, oy)) = orig_pt {
                                g { pointer_events: "none",
                                    circle { cx: "{ox:.1}", cy: "{oy:.1}", r: "11", fill: "{palette.origin}", opacity: "0.22" }
                                    circle { cx: "{ox:.1}", cy: "{oy:.1}", r: "4.8", fill: "{palette.origin}", stroke: "#ffffff", stroke_width: "1.6" }
                                    text {
                                        x: "{ox + 9.0:.1}",
                                        y: "{oy - 8.0:.1}",
                                        fill: "{palette.label}",
                                        font_size: "11",
                                        font_weight: "600",
                                        "{route.origin.name}"
                                    }
                                }
                            }
                            if let Some((dx, dy)) = dest_pt {
                                g { pointer_events: "none",
                                    circle { cx: "{dx:.1}", cy: "{dy:.1}", r: "11", fill: "{palette.destination}", opacity: "0.22" }
                                    circle { cx: "{dx:.1}", cy: "{dy:.1}", r: "4.8", fill: "{palette.destination}", stroke: "#ffffff", stroke_width: "1.6" }
                                    text {
                                        x: "{dx + 9.0:.1}",
                                        y: "{dy - 8.0:.1}",
                                        fill: "{palette.label}",
                                        font_size: "11",
                                        font_weight: "600",
                                        "{route.destination.name}"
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

/// Props for [`Legend`].
#[derive(Props, Clone, PartialEq)]
pub struct LegendProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child elements.
    pub children: Element,
}

/// Legend slot for choropleth or route keys.
#[component]
pub fn Legend(props: LegendProps) -> Element {
    rsx! {
        div {
            "data-world-map-legend": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Tooltip`].
#[derive(Props, Clone, PartialEq)]
pub struct TooltipProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Live tooltip displaying the hovered or selected country name and choropleth value.
#[component]
pub fn Tooltip(props: TooltipProps) -> Element {
    let ctx = use_context::<WorldMapContext>();
    let hovered = (ctx.hovered_country)();
    let selected = (ctx.selected_country)();
    let values = (ctx.country_values)();

    let Some(country) = hovered.or(selected) else {
        return rsx! {};
    };
    let metric = values.get(&country).copied();

    rsx! {
        div {
            "data-world-map-tooltip": "true",
            role: "status",
            ..props.attributes,
            span { "{country}" }
            if let Some(val) = metric {
                span { " · {val:.0}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn haversine_london_to_nyc_is_accurate() {
        let london = GeoLocation::new("London", 51.5072, -0.1276);
        let nyc = GeoLocation::new("New York", 40.7128, -74.0060);
        let km = distance_km(&london, &nyc);
        assert!((km - 5570.0).abs() < 25.0, "expected ~5570 km, got {km}");
        let nm = distance_nautical_miles(&london, &nyc);
        assert!((nm - 3008.0).abs() < 20.0, "expected ~3008 nm, got {nm}");
    }

    #[test]
    fn bearing_and_compass_work() {
        let kl = GeoLocation::new("Port Klang", 3.0005, 101.3928);
        let tokyo = GeoLocation::new("Tokyo", 35.6528, 139.8395);
        let deg = initial_bearing_deg(&kl, &tokyo);
        assert!(
            (35.0..=55.0).contains(&deg),
            "expected NE bearing, got {deg}"
        );
        assert_eq!(compass_direction(deg), "NE");
    }

    #[test]
    fn great_circle_slerp_preserves_endpoints() {
        let a = GeoLocation::new("Singapore", 1.2644, 103.8220);
        let b = GeoLocation::new("Rotterdam", 51.9244, 4.4777);
        let pts = great_circle_points(&a, &b, 32);
        assert_eq!(pts.len(), 33);
        assert!((pts[0].0 - a.lon).abs() < 0.01);
        assert!((pts[0].1 - a.lat).abs() < 0.01);
        assert!((pts[32].0 - b.lon).abs() < 0.01);
        assert!((pts[32].1 - b.lat).abs() < 0.01);
    }

    #[test]
    fn bundled_countries_contain_malaysia() {
        assert_eq!(COUNTRIES.len(), 177);
        let my = country_center("Malaysia").expect("Malaysia centroid should exist");
        assert!(my.lat > 0.0 && my.lon > 95.0);
    }
}
