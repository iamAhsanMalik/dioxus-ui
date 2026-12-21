//! Headless `GridLayout` dashboard board primitive (`Root`, `Item`, `Handle`,
//! `ResizeHandle`) with CSS Grid placement, keyboard move/resize, and zero
//! `document::eval`.

use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

/// Grid placement rectangle for a single widget in [`Root`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridItemRect {
    /// Unique widget identifier.
    pub id: String,
    /// 1-based starting column.
    pub col: usize,
    /// 1-based starting row.
    pub row: usize,
    /// Column span (`>= 1`).
    pub col_span: usize,
    /// Row span (`>= 1`).
    pub row_span: usize,
}

impl GridItemRect {
    /// Create a new grid item placement rectangle.
    pub fn new(
        id: impl Into<String>,
        col: usize,
        row: usize,
        col_span: usize,
        row_span: usize,
    ) -> Self {
        Self {
            id: id.into(),
            col: col.max(1),
            row: row.max(1),
            col_span: col_span.max(1),
            row_span: row_span.max(1),
        }
    }
}

/// Clamp a [`GridItemRect`] so it stays within `1..=columns`.
pub fn clamp_item_rect(rect: &GridItemRect, columns: usize) -> GridItemRect {
    let cols = columns.max(1);
    let col_span = rect.col_span.clamp(1, cols);
    let max_col = cols.saturating_sub(col_span) + 1;
    let col = rect.col.clamp(1, max_col);
    GridItemRect {
        id: rect.id.clone(),
        col,
        row: rect.row.max(1),
        col_span,
        row_span: rect.row_span.max(1),
    }
}

/// Move a widget by `(dcol, drow)` clamped to `columns`.
pub fn nudge_item_rect(
    rect: &GridItemRect,
    dcol: isize,
    drow: isize,
    columns: usize,
) -> GridItemRect {
    let next_col = rect.col.saturating_add_signed(dcol).max(1);
    let next_row = rect.row.saturating_add_signed(drow).max(1);
    clamp_item_rect(
        &GridItemRect {
            id: rect.id.clone(),
            col: next_col,
            row: next_row,
            col_span: rect.col_span,
            row_span: rect.row_span,
        },
        columns,
    )
}

/// Resize a widget by `(dcol_span, drow_span)` clamped to `columns`.
pub fn resize_item_rect(
    rect: &GridItemRect,
    dcol_span: isize,
    drow_span: isize,
    columns: usize,
) -> GridItemRect {
    let next_col_span = (rect.col_span as isize + dcol_span).max(1) as usize;
    let next_row_span = (rect.row_span as isize + drow_span).max(1) as usize;
    clamp_item_rect(
        &GridItemRect {
            id: rect.id.clone(),
            col: rect.col,
            row: rect.row,
            col_span: next_col_span,
            row_span: next_row_span,
        },
        columns,
    )
}

#[derive(Clone, Copy)]
struct GridLayoutContext {
    columns: usize,
    items: Signal<Vec<GridItemRect>>,
    active_id: Signal<Option<String>>,
    locked: ReadSignal<bool>,
    on_layout_change: Option<Callback<Vec<GridItemRect>>>,
}

impl GridLayoutContext {
    fn rect_for(&self, id: &str, fallback: GridItemRect) -> GridItemRect {
        (self.items)()
            .iter()
            .find(|item| item.id == id)
            .cloned()
            .unwrap_or_else(|| clamp_item_rect(&fallback, self.columns))
    }

    fn update_item(
        &mut self,
        id: &str,
        fallback: GridItemRect,
        f: impl FnOnce(&GridItemRect) -> GridItemRect,
    ) {
        if (self.locked)() {
            return;
        }
        let mut list = (self.items)();
        if let Some(slot) = list.iter_mut().find(|item| item.id == id) {
            *slot = f(slot);
        } else {
            let clamped = clamp_item_rect(&fallback, self.columns);
            list.push(f(&clamped));
        }
        self.items.set(list.clone());
        if let Some(cb) = self.on_layout_change {
            cb.call(list);
        }
    }
}

#[derive(Clone)]
struct GridItemContext {
    fallback: GridItemRect,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Number of equal-width grid columns.
    #[props(default = 12)]
    pub columns: usize,
    /// Height of each grid row in pixels.
    #[props(default = 96)]
    pub row_height: usize,
    /// Gap between grid tracks in pixels.
    #[props(default = 12)]
    pub gap: usize,
    /// Initial widget placements.
    #[props(default)]
    pub default_items: Vec<GridItemRect>,
    /// Lock the grid to prevent moving or resizing items.
    #[props(default)]
    pub locked: ReadSignal<bool>,
    /// Callback invoked whenever a widget moves or resizes.
    #[props(default)]
    pub on_layout_change: Option<Callback<Vec<GridItemRect>>>,
    /// Accessible label for the dashboard region.
    #[props(default = "Dashboard grid layout".to_string())]
    pub aria_label: String,
    /// Extra attributes merged onto the root grid container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// [`Item`] widgets.
    pub children: Element,
}

/// Root CSS-Grid dashboard board provider.
///
/// # Example
/// ```rust
/// use dioxus::prelude::*;
/// use dioxus_primitives::GridLayout;
///
/// fn app() -> Element {
///     rsx! {
///         GridLayout::Root {
///             columns: 6,
///             GridLayout::Item {
///                 id: "metrics".to_string(),
///                 default_col: 1,
///                 default_row: 1,
///                 default_col_span: 3,
///                 default_row_span: 1,
///                 GridLayout::Handle { "Metrics" }
///                 GridLayout::ResizeHandle {}
///             }
///         }
///     }
/// }
/// ```
#[component]
pub fn Root(props: RootProps) -> Element {
    let cols = props.columns.max(1);
    let initial: Vec<GridItemRect> = props
        .default_items
        .iter()
        .map(|r| clamp_item_rect(r, cols))
        .collect();
    let items = use_signal(move || initial);
    let active_id = use_signal(|| None::<String>);

    use_context_provider(move || GridLayoutContext {
        columns: cols,
        items,
        active_id,
        locked: props.locked,
        on_layout_change: props.on_layout_change,
    });

    let grid_style = format!(
        "display: grid; grid-template-columns: repeat({}, minmax(0, 1fr)); grid-auto-rows: {}px; gap: {}px;",
        cols, props.row_height, props.gap
    );

    rsx! {
        div {
            role: "region",
            aria_label: "{props.aria_label}",
            "data-grid-layout": "",
            "data-columns": "{cols}",
            "data-locked": (props.locked)().to_string(),
            style: "{grid_style}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Unique widget id.
    pub id: String,
    /// Fallback 1-based column if not provided in `default_items`.
    #[props(default = 1)]
    pub default_col: usize,
    /// Fallback 1-based row if not provided in `default_items`.
    #[props(default = 1)]
    pub default_row: usize,
    /// Fallback column span.
    #[props(default = 4)]
    pub default_col_span: usize,
    /// Fallback row span.
    #[props(default = 2)]
    pub default_row_span: usize,
    /// Extra attributes merged onto the widget container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Widget header, handles, and body.
    pub children: Element,
}

/// Positioned widget tile inside a [`Root`] dashboard grid.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx = use_context::<GridLayoutContext>();
    let fallback = GridItemRect::new(
        props.id.clone(),
        props.default_col,
        props.default_row,
        props.default_col_span,
        props.default_row_span,
    );
    let fb_for_ctx = fallback.clone();
    use_context_provider(move || GridItemContext {
        fallback: fb_for_ctx.clone(),
    });

    let rect = ctx.rect_for(&props.id, fallback);
    let is_active = (ctx.active_id)().as_deref() == Some(props.id.as_str());
    let placement = format!(
        "grid-column: {} / span {}; grid-row: {} / span {};",
        rect.col, rect.col_span, rect.row, rect.row_span
    );

    rsx! {
        article {
            "data-grid-item": "{props.id}",
            "data-col": "{rect.col}",
            "data-row": "{rect.row}",
            "data-col-span": "{rect.col_span}",
            "data-row-span": "{rect.row_span}",
            "data-active": is_active.to_string(),
            style: "{placement}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Handle`].
#[derive(Props, Clone, PartialEq)]
pub struct HandleProps {
    /// Accessible label describing keyboard move/resize instructions.
    #[props(default = "Move widget with arrow keys, hold Shift to resize".to_string())]
    pub aria_label: String,
    /// Extra attributes merged onto the handle element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Handle label or icon.
    pub children: Element,
}

/// Focusable move handle for a [`Item`] widget.
#[component]
pub fn Handle(props: HandleProps) -> Element {
    let mut ctx = use_context::<GridLayoutContext>();
    let item = use_context::<GridItemContext>();
    let id = item.fallback.id.clone();
    let fb_key = item.fallback.clone();
    let id_focus = id.clone();

    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-grid-handle": "{id}",
            onfocus: move |_| ctx.active_id.set(Some(id_focus.clone())),
            onblur: move |_| ctx.active_id.set(None),
            onkeydown: move |evt: KeyboardEvent| {
                let shift = evt.modifiers().shift();
                let (dx, dy) = match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => (1, 0),
                    Key::Named(NamedKey::ArrowLeft) => (-1, 0),
                    Key::Named(NamedKey::ArrowDown) => (0, 1),
                    Key::Named(NamedKey::ArrowUp) => (0, -1),
                    _ => return,
                };
                evt.prevent_default();
                let cols = ctx.columns;
                ctx.update_item(&id, fb_key.clone(), move |cur| {
                    if shift {
                        resize_item_rect(cur, dx, dy, cols)
                    } else {
                        nudge_item_rect(cur, dx, dy, cols)
                    }
                });
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`ResizeHandle`].
#[derive(Props, Clone, PartialEq)]
pub struct ResizeHandleProps {
    /// Accessible label for the resize control.
    #[props(default = "Resize widget".to_string())]
    pub aria_label: String,
    /// Extra attributes merged onto the resize handle button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom icon/label (defaults to `⤡`).
    #[props(default)]
    pub children: Element,
}

/// Click- and keyboard-accessible resize handle for a [`Item`] widget.
#[component]
pub fn ResizeHandle(props: ResizeHandleProps) -> Element {
    let mut ctx = use_context::<GridLayoutContext>();
    let item = use_context::<GridItemContext>();
    let id_click = item.fallback.id.clone();
    let fb_click = item.fallback.clone();
    let id_key = item.fallback.id.clone();
    let fb_key = item.fallback.clone();

    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-grid-resize-handle": "{item.fallback.id}",
            onclick: move |_| {
                let cols = ctx.columns;
                ctx.update_item(&id_click, fb_click.clone(), move |cur| {
                    let next_span = if cur.col_span < cols {
                        cur.col_span + 1
                    } else {
                        1
                    };
                    clamp_item_rect(
                        &GridItemRect {
                            col_span: next_span,
                            ..cur.clone()
                        },
                        cols,
                    )
                });
            },
            onkeydown: move |evt: KeyboardEvent| {
                let (dx, dy) = match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => (1, 0),
                    Key::Named(NamedKey::ArrowLeft) => (-1, 0),
                    Key::Named(NamedKey::ArrowDown) => (0, 1),
                    Key::Named(NamedKey::ArrowUp) => (0, -1),
                    _ => return,
                };
                evt.prevent_default();
                let cols = ctx.columns;
                ctx.update_item(&id_key, fb_key.clone(), move |cur| {
                    resize_item_rect(cur, dx, dy, cols)
                });
            },
            ..props.attributes,
            if props.children == VNode::empty() {
                "⤡"
            } else {
                {props.children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_nudge_and_resize_respect_grid_bounds() {
        let item = GridItemRect::new("kpi", 10, 1, 4, 2);
        let clamped = clamp_item_rect(&item, 12);
        assert_eq!(clamped.col, 9);
        assert_eq!(clamped.col_span, 4);

        let moved = nudge_item_rect(&clamped, -10, -5, 12);
        assert_eq!(moved.col, 1);
        assert_eq!(moved.row, 1);

        let resized = resize_item_rect(&moved, 2, 1, 12);
        assert_eq!(resized.col_span, 6);
        assert_eq!(resized.row_span, 3);
    }
}
