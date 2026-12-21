//! Accessible resizable split-pane primitive with keyboard and pointer resizing.

use crate::data_flag;
use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

/// Layout orientation for a [`Group`] of resizable panels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Orientation {
    /// Panels are laid out side by side horizontally.
    #[default]
    Horizontal,
    /// Panels are stacked vertically.
    Vertical,
}

impl Orientation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

#[derive(Clone, Copy)]
struct ResizableCtx {
    orientation: ReadSignal<Orientation>,
    sizes: Signal<Vec<f64>>,
    min_sizes: Signal<Vec<f64>>,
    max_sizes: Signal<Vec<f64>>,
    active_drag: Signal<Option<(usize, f64)>>,
    on_layout_change: Callback<Vec<f64>>,
}

impl ResizableCtx {
    fn ensure_panel(&mut self, index: usize, default_size: f64, min_size: f64, max_size: f64) {
        let mut sizes = self.sizes.write();
        let mut mins = self.min_sizes.write();
        let mut maxs = self.max_sizes.write();
        while sizes.len() <= index {
            sizes.push(default_size);
        }
        while mins.len() <= index {
            mins.push(5.0);
        }
        while maxs.len() <= index {
            maxs.push(95.0);
        }
        if min_size.is_finite() {
            mins[index] = min_size;
        }
        if max_size.is_finite() {
            maxs[index] = max_size;
        }
    }

    fn size_at(&self, index: usize, fallback: f64) -> f64 {
        self.sizes.read().get(index).copied().unwrap_or(fallback)
    }

    fn bounds_at(&self, index: usize) -> (f64, f64) {
        let min_v = self.min_sizes.read().get(index).copied().unwrap_or(5.0);
        let max_v = self.max_sizes.read().get(index).copied().unwrap_or(95.0);
        let min_safe = if min_v.is_finite() { min_v } else { 0.0 };
        let max_safe = if max_v.is_finite() { max_v } else { 100.0 };
        if min_safe <= max_safe {
            (min_safe, max_safe)
        } else {
            (max_safe, min_safe)
        }
    }

    fn resize_pair(&mut self, left_idx: usize, delta_pct: f64) {
        if !delta_pct.is_finite() {
            return;
        }
        let right_idx = left_idx + 1;
        let updated = {
            let mut sizes = self.sizes.write();
            let mins = self.min_sizes.read();
            let maxs = self.max_sizes.read();
            if right_idx >= sizes.len() {
                return;
            }
            let total = sizes[left_idx] + sizes[right_idx];
            if !total.is_finite() {
                return;
            }
            let min_l = mins.get(left_idx).copied().unwrap_or(5.0);
            let max_l = maxs.get(left_idx).copied().unwrap_or(95.0);
            let min_r = mins.get(right_idx).copied().unwrap_or(5.0);
            let max_r = maxs.get(right_idx).copied().unwrap_or(95.0);

            let lower = min_l.max(total - max_r);
            let upper = max_l.min(total - min_r);
            if !lower.is_finite() || !upper.is_finite() || lower > upper {
                return;
            }
            let candidate = sizes[left_idx] + delta_pct;
            if !candidate.is_finite() {
                return;
            }
            let new_left = candidate.clamp(lower, upper);
            let new_right = (total - new_left).max(0.0);
            sizes[left_idx] = new_left;
            sizes[right_idx] = new_right;
            sizes.clone()
        };
        self.on_layout_change.call(updated);
    }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Horizontal or vertical panel layout (defaults to [`Orientation::Horizontal`]).
    #[props(default)]
    pub orientation: ReadSignal<Orientation>,

    /// Optional initial panel percentage sizes (e.g. `vec![30.0, 70.0]`).
    #[props(default)]
    pub default_sizes: Vec<f64>,

    /// Called whenever panel percentage sizes change.
    #[props(default)]
    pub on_layout_change: Callback<Vec<f64>>,

    /// Additional attributes applied to the group container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Alternating [`Panel`] and [`Handle`] children.
    pub children: Element,
}

/// Container coordinating layout and sizing across resizable [`Panel`] children.
///
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::Resizable;
///
/// #[component]
/// fn Demo() -> Element {
///     rsx! {
///         Resizable::Group {
///             default_sizes: vec![30.0, 70.0],
///             Resizable::Panel { index: 0, default_size: 30.0, "Sidebar" }
///             Resizable::Handle { index: 0 }
///             Resizable::Panel { index: 1, default_size: 70.0, "Main" }
///         }
///     }
/// }
/// ```
#[component]
pub fn Group(props: GroupProps) -> Element {
    let initial = props.default_sizes.clone();
    let count = initial.len();
    let sizes = use_signal(move || initial);
    let min_sizes = use_signal(move || vec![5.0; count]);
    let max_sizes = use_signal(move || vec![95.0; count]);
    let active_drag = use_signal(|| Option::<(usize, f64)>::None);

    let mut ctx = use_context_provider(|| ResizableCtx {
        orientation: props.orientation,
        sizes,
        min_sizes,
        max_sizes,
        active_drag,
        on_layout_change: props.on_layout_change,
    });

    let orient = (props.orientation)();
    let flex_dir = match orient {
        Orientation::Horizontal => "row",
        Orientation::Vertical => "column",
    };

    rsx! {
        div {
            "data-panel-group": "true",
            "data-orientation": orient.as_str(),
            style: "display: flex; flex-direction: {flex_dir}; width: 100%; height: 100%;",
            onpointermove: move |evt: PointerEvent| {
                if let Some((handle_idx, prev)) = (ctx.active_drag)() {
                    let coords = evt.client_coordinates();
                    let curr = match (ctx.orientation)() {
                        Orientation::Horizontal => coords.x,
                        Orientation::Vertical => coords.y,
                    };
                    let delta_px = curr - prev;
                    if delta_px.abs() >= 2.0 {
                        ctx.active_drag.set(Some((handle_idx, curr)));
                        ctx.resize_pair(handle_idx, delta_px * 0.2);
                    }
                }
            },
            onpointerup: move |_| {
                if (ctx.active_drag)().is_some() {
                    ctx.active_drag.set(None);
                }
            },
            onpointercancel: move |_| {
                if (ctx.active_drag)().is_some() {
                    ctx.active_drag.set(None);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Zero-based index of this panel inside [`Group`].
    pub index: usize,

    /// Default percentage size (0.0..=100.0).
    #[props(default = 50.0)]
    pub default_size: f64,

    /// Minimum percentage size (defaults to `5.0`).
    #[props(default = 5.0)]
    pub min_size: f64,

    /// Maximum percentage size (defaults to `95.0`).
    #[props(default = 95.0)]
    pub max_size: f64,

    /// Additional attributes applied to the panel element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Panel contents.
    pub children: Element,
}

/// Resizable panel whose flex-basis tracks the group's percentage layout.
#[component]
pub fn Panel(props: PanelProps) -> Element {
    let mut ctx: ResizableCtx = use_context();
    use_hook(|| {
        ctx.ensure_panel(
            props.index,
            props.default_size,
            props.min_size,
            props.max_size,
        );
    });

    let size = ctx.size_at(props.index, props.default_size);

    rsx! {
        div {
            "data-panel": "true",
            "data-panel-index": "{props.index}",
            style: "flex: {size} 1 0%; overflow: auto;",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Handle`].
#[derive(Props, Clone, PartialEq)]
pub struct HandleProps {
    /// Index of the panel immediately before this resize handle.
    pub index: usize,

    /// Keyboard step delta in percentage points (defaults to `5.0`).
    #[props(default = 5.0)]
    pub step: f64,

    /// Whether resizing via this handle is disabled.
    #[props(default)]
    pub disabled: ReadSignal<bool>,

    /// Additional attributes applied to the handle element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,

    /// Optional custom grip indicator inside the handle.
    #[props(default)]
    pub children: Element,
}

/// Interactive separator handle (`role="separator"`) that resizes adjacent panels via keyboard.
#[component]
pub fn Handle(props: HandleProps) -> Element {
    let mut ctx: ResizableCtx = use_context();
    let orient = (ctx.orientation)();
    let disabled = (props.disabled)();
    let current = ctx.size_at(props.index, 50.0).round() as i64;
    let (min_bound, max_bound) = ctx.bounds_at(props.index);
    let aria_min = min_bound.round() as i64;
    let aria_max = max_bound.round() as i64;
    let aria_orientation = match orient {
        Orientation::Horizontal => "vertical",
        Orientation::Vertical => "horizontal",
    };

    rsx! {
        div {
            role: "separator",
            tabindex: if disabled { "-1" } else { "0" },
            aria_orientation,
            aria_valuenow: "{current}",
            aria_valuemin: "{aria_min}",
            aria_valuemax: "{aria_max}",
            aria_disabled: disabled.then_some("true"),
            "data-panel-handle": "true",
            "data-orientation": orient.as_str(),
            "data-disabled": data_flag(disabled),
            onkeydown: move |evt: KeyboardEvent| {
                if disabled {
                    return;
                }
                let delta = match (orient, evt.key()) {
                    (Orientation::Horizontal, Key::Named(NamedKey::ArrowLeft))
                    | (Orientation::Vertical, Key::Named(NamedKey::ArrowUp)) => Some(-props.step),
                    (Orientation::Horizontal, Key::Named(NamedKey::ArrowRight))
                    | (Orientation::Vertical, Key::Named(NamedKey::ArrowDown)) => Some(props.step),
                    _ => None,
                };
                if let Some(d) = delta {
                    evt.prevent_default();
                    ctx.resize_pair(props.index, d);
                }
            },
            onpointerdown: move |evt: PointerEvent| {
                if disabled {
                    return;
                }
                let coords = evt.client_coordinates();
                let pos = match orient {
                    Orientation::Horizontal => coords.x,
                    Orientation::Vertical => coords.y,
                };
                ctx.active_drag.set(Some((props.index, pos)));
            },
            ..props.attributes,
            {props.children}
        }
    }
}
