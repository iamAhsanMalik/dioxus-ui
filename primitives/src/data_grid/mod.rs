//! Headless compound `DataGrid` primitive powered by a lean, Dioxus-native engine.
//!
//! Provides WAI-ARIA grid semantics (`role="grid"`, `aria-rowcount`, `aria-colcount`,
//! `aria-rowindex`, `aria-selected`, `aria-multiselectable`, `aria-sort`),
//! roving-tabindex keyboard navigation with scoped browser focus, memoized
//! search/filter/multi-sort/aggregates/pagination, row selection, virtualization,
//! inline cell editing, collapsible group headers, layout persistence, and
//! zero-`document::eval` CSV export.

pub mod engine;
pub mod layout;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

pub use engine::{
    AggValue, Aggregate, CellValue, ColumnDef, Filter, FilterModel, FilterOp, GridPage, GridQuery,
    GridState, LocalProvider, MultiSort, QueryModel, Sort, ViewMode,
};
pub use layout::{load_layout, save_layout, GridLayout};

use crate::data_flag;

static NEXT_GRID_DOM_ID: AtomicUsize = AtomicUsize::new(1);

/// String sort/projection function for a row type `T`.
pub type SortKeyFn<T> = fn(&T) -> String;

/// Numeric sort/aggregate projection function for a row type `T`.
pub type SortNumFn<T> = fn(&T) -> f64;

/// Cell renderer function for a row type `T`.
pub type CellRenderFn<T> = fn(&T) -> Element;

/// Column definition for [`Root()`] and styled data-grid wrappers.
#[derive(Clone)]
pub struct GridColumn<T: 'static> {
    /// Stable column identifier used for sorting, filtering, pinning, and aggregates.
    pub key: &'static str,
    /// Human-readable column header label.
    pub label: &'static str,
    /// Cell renderer callback.
    pub render: CellRenderFn<T>,
    /// Optional text sort/filter projection.
    pub sort_key: Option<SortKeyFn<T>>,
    /// Optional numeric sort/filter/aggregate projection.
    pub sort_num: Option<SortNumFn<T>>,
    /// Optional footer aggregate calculation.
    pub aggregate: Option<Aggregate>,
    /// Optional initial value extractor enabling inline editing on this column.
    pub edit_seed: Option<SortKeyFn<T>>,
}

impl<T: 'static> PartialEq for GridColumn<T> {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
            && self.label == other.label
            && self.aggregate == other.aggregate
            && self.sort_key.is_some() == other.sort_key.is_some()
            && self.sort_num.is_some() == other.sort_num.is_some()
            && self.edit_seed.is_some() == other.edit_seed.is_some()
    }
}

impl<T: 'static> GridColumn<T> {
    /// Create a new column with a key, header label, and cell renderer.
    pub fn new(key: &'static str, label: &'static str, render: CellRenderFn<T>) -> Self {
        Self {
            key,
            label,
            render,
            sort_key: None,
            sort_num: None,
            aggregate: None,
            edit_seed: None,
        }
    }

    /// Enable case-insensitive text sorting and text filtering on this column.
    pub fn sortable(mut self, proj: SortKeyFn<T>) -> Self {
        self.sort_key = Some(proj);
        self
    }

    /// Enable numeric sorting, numeric filtering, and numeric aggregation on this column.
    pub fn sortable_num(mut self, proj: SortNumFn<T>) -> Self {
        self.sort_num = Some(proj);
        self
    }

    /// Attach a footer aggregate (sum, avg, min, max, count) to this column.
    pub fn aggregate(mut self, agg: Aggregate) -> Self {
        self.aggregate = Some(agg);
        self
    }

    /// Enable inline editing on this column with a text seed extractor.
    pub fn editable(mut self, seed: SortKeyFn<T>) -> Self {
        self.edit_seed = Some(seed);
        self
    }

    /// Returns `true` if the column can be sorted.
    pub fn is_sortable(&self) -> bool {
        self.sort_key.is_some() || self.sort_num.is_some()
    }

    /// Returns `true` if the column supports inline cell editing.
    pub fn is_editable(&self) -> bool {
        self.edit_seed.is_some()
    }
}

/// Non-generic reactive context shared by all `DataGrid::*` compound parts.
#[derive(Clone, Copy)]
pub struct DataGridContext {
    /// Core grid state (search, primary sort, page, page size, selection, view mode).
    pub state: Signal<GridState>,
    /// Per-column active filters.
    pub filters: Signal<HashMap<&'static str, (FilterOp, String)>>,
    /// Secondary multi-sort chain (`(column_key, ascending)`).
    pub extra_sorts: Signal<Vec<(&'static str, bool)>>,
    /// Hidden column keys.
    pub hidden_cols: Signal<HashSet<&'static str>>,
    /// Pinned (sticky-left) column keys.
    pub pinned_cols: Signal<HashSet<&'static str>>,
    /// Custom column widths in pixels.
    pub col_widths: Signal<HashMap<&'static str, f64>>,
    /// Collapsed group keys for grouped tables.
    pub collapsed_groups: Signal<HashSet<String>>,
    /// Current vertical scroll offset inside [`Viewport()`] for virtualization.
    pub scroll_top: Signal<f64>,
    /// Computed column aggregates over the active filtered set.
    pub aggregates: Memo<Vec<(String, AggValue)>>,
    /// Total matching rows across all pages.
    pub total: Memo<usize>,
    /// Zero-based active page index.
    pub page_index: Memo<usize>,
    /// Total page count (at least 1).
    pub page_count: Memo<usize>,
    /// Active page size.
    pub page_size: Memo<usize>,
    /// Number of visible data columns.
    pub data_col_count: Memo<usize>,
    /// Whether row selection is enabled.
    pub selectable: ReadSignal<bool>,
    /// Row IDs currently visible on the active page.
    pub visible_row_ids: Memo<Vec<String>>,
    /// Currently focused cell `(row_idx, col_idx)` for roving tabindex.
    pub focus_cell: Signal<Option<(usize, usize)>>,
    /// Whether focus moved via keyboard navigation.
    pub kbd_nav: Signal<bool>,
    /// Unique DOM id for the mounted table element.
    pub grid_dom_id: Signal<String>,
}

impl DataGridContext {
    /// Returns the active search query string.
    pub fn search(&self) -> String {
        self.state.read().search().to_string()
    }

    /// Updates the global search string and resets to page 0.
    pub fn set_search(&mut self, query: impl Into<String>) {
        self.state.write().set_search(query);
    }

    /// Cycles tri-state primary sort (`asc -> desc -> none`) on `col` and clears extra sorts.
    pub fn toggle_sort(&mut self, col: &'static str) {
        self.state.write().toggle_sort(col);
        self.extra_sorts.write().clear();
    }

    /// Shift-click style multi-sort on `col`.
    pub fn toggle_multi_sort(&mut self, col: &'static str) {
        let primary_matches = self.state.read().sort().is_some_and(|s| s.key() == col);
        if self.state.read().sort().is_none() || primary_matches {
            self.state.write().toggle_sort(col);
            return;
        }
        let mut xs = self.extra_sorts.write();
        match xs.iter().position(|(k, _)| *k == col) {
            Some(i) if xs[i].1 => xs[i].1 = false,
            Some(i) => {
                xs.remove(i);
            }
            None => xs.push((col, true)),
        }
        self.state.write().set_page(0);
    }

    /// Clears all active sorts while preserving search, selection, and view mode.
    pub fn clear_sorts(&mut self) {
        self.state.write().clear_sort();
        self.extra_sorts.write().clear();
    }

    /// Returns `Some(true)` for ascending, `Some(false)` for descending, or `None` if unsorted.
    pub fn sort_dir_for(&self, key: &str) -> Option<bool> {
        self.state.read().sort_dir_for(key).or_else(|| {
            self.extra_sorts
                .read()
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, asc)| *asc)
        })
    }

    /// Sets or clears a column filter and resets to page 0.
    pub fn set_filter(&mut self, col: &'static str, op: FilterOp, value: impl Into<String>) {
        let val = value.into();
        let valueless = matches!(op, FilterOp::IsEmpty | FilterOp::IsNotEmpty);
        if !valueless && val.trim().is_empty() {
            self.filters.write().remove(col);
        } else {
            self.filters.write().insert(col, (op, val));
        }
        self.state.write().set_page(0);
    }

    /// Removes a single column filter and resets to page 0.
    pub fn clear_filter(&mut self, col: &'static str) {
        self.filters.write().remove(col);
        self.state.write().set_page(0);
    }

    /// Clears all active column filters and resets to page 0.
    pub fn clear_filters(&mut self) {
        self.filters.write().clear();
        self.state.write().set_page(0);
    }

    /// Toggle whether `col` is hidden.
    pub fn toggle_column_visibility(&mut self, col: &'static str) {
        let mut h = self.hidden_cols.write();
        if !h.remove(col) {
            h.insert(col);
        }
    }

    /// Returns `true` if `col` is currently hidden.
    pub fn is_column_hidden(&self, col: &str) -> bool {
        self.hidden_cols.read().contains(col)
    }

    /// Toggle sticky-left pinning for `col`.
    pub fn toggle_column_pin(&mut self, col: &'static str) {
        let mut p = self.pinned_cols.write();
        if !p.remove(col) {
            p.insert(col);
        }
    }

    /// Returns `true` if `col` is pinned.
    pub fn is_column_pinned(&self, col: &str) -> bool {
        self.pinned_cols.read().contains(col)
    }

    /// Set a custom pixel width for `col` (clamped to at least 48px).
    pub fn set_column_width(&mut self, col: &'static str, px: f64) {
        if !px.is_finite() {
            return;
        }
        self.col_widths.write().insert(col, px.clamp(48.0, 2000.0));
    }

    /// Returns custom pixel width for `col`, if configured.
    pub fn column_width(&self, col: &str) -> Option<f64> {
        self.col_widths.read().get(col).copied()
    }

    /// Reset hidden, pinned, and resized column layout back to defaults.
    pub fn reset_layout(&mut self) {
        self.hidden_cols.write().clear();
        self.pinned_cols.write().clear();
        self.col_widths.write().clear();
    }

    /// Toggle collapse state of a row group header.
    pub fn toggle_group(&mut self, group_key: &str) {
        let mut g = self.collapsed_groups.write();
        if !g.remove(group_key) {
            g.insert(group_key.to_string());
        }
    }

    /// Returns `true` if `group_key` is currently collapsed.
    pub fn is_group_collapsed(&self, group_key: &str) -> bool {
        self.collapsed_groups.read().contains(group_key)
    }

    /// Look up the computed aggregate value for a column key.
    pub fn aggregate_for(&self, key: &str) -> Option<AggValue> {
        self.aggregates
            .read()
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    }

    /// Toggles selection for a single row ID.
    pub fn toggle_row(&mut self, id: &str) {
        self.state.write().toggle_row(id);
    }

    /// Returns `true` if `id` is selected.
    pub fn is_selected(&self, id: &str) -> bool {
        self.state.read().is_selected(id)
    }

    /// Toggles selection for all rows currently visible on the active page.
    pub fn toggle_visible_page(&mut self) {
        let ids = self.visible_row_ids.read().clone();
        self.state.write().toggle_page(&ids);
    }

    /// Returns `true` if all visible rows on the active page are selected.
    pub fn all_visible_selected(&self) -> bool {
        let ids = self.visible_row_ids.read();
        let st = self.state.read();
        !ids.is_empty() && ids.iter().all(|id| st.is_selected(id))
    }

    /// Number of currently selected rows across all pages.
    pub fn selected_count(&self) -> usize {
        self.state.read().selection_count()
    }

    /// Navigates to the previous page if available.
    pub fn prev_page(&mut self) {
        let cur = self.state.read().page();
        if cur > 0 {
            self.state.write().set_page(cur - 1);
        }
    }

    /// Navigates to the next page if available.
    pub fn next_page(&mut self) {
        let cur = self.state.read().page();
        let max_page = self.page_count.read().saturating_sub(1);
        if cur < max_page {
            self.state.write().set_page(cur + 1);
        }
    }

    /// Navigates to an explicit zero-based page index.
    pub fn set_page(&mut self, page: usize) {
        let max_page = self.page_count.read().saturating_sub(1);
        self.state.write().set_page(page.min(max_page));
    }

    /// Updates the page size and resets to page 0.
    pub fn set_page_size(&mut self, size: usize) {
        self.state.write().set_page_size(size.max(1));
    }
}

/// Typed reactive page context provided by [`Root()`] for custom row rendering.
#[derive(Clone, Copy)]
pub struct DataGridRowsContext<T: Clone + PartialEq + 'static> {
    /// Current computed or remote [`GridPage<T>`].
    pub page: Memo<GridPage<T>>,
    /// Active column definitions.
    pub columns: Signal<Vec<GridColumn<T>>>,
}

/// Access the non-generic [`DataGridContext`] inside a [`Root()`] subtree.
pub fn use_data_grid_context() -> DataGridContext {
    use_context::<DataGridContext>()
}

/// Access the typed [`DataGridRowsContext<T>`] inside a [`Root()`] subtree.
pub fn use_data_grid_rows<T: Clone + PartialEq + 'static>() -> DataGridRowsContext<T> {
    use_context::<DataGridRowsContext<T>>()
}

/// Focus the active keyboard-navigated cell in the browser DOM using typed `web_sys` APIs.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn focus_kbd_cell_dom(grid_dom_id: &str) {
    use wasm_bindgen::JsCast;
    let selector = format!("#{grid_dom_id} [data-kbd-focus='true']");
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector(&selector).ok().flatten())
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = el.focus();
    }
}

/// No-op DOM focus helper on non-WASM targets.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn focus_kbd_cell_dom(_grid_dom_id: &str) {}

/// Format a table of headers and row strings into RFC-4180 CSV.
pub fn encode_csv(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    for (i, h) in headers.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        csv_push(&mut out, h);
    }
    out.push('\n');
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            csv_push(&mut out, cell);
        }
        out.push('\n');
    }
    out
}

/// Push a single RFC-4180 escaped CSV field.
fn csv_push(out: &mut String, val: &str) {
    if val.contains([',', '"', '\n', '\r']) {
        out.push('"');
        for ch in val.chars() {
            if ch == '"' {
                out.push('"');
            }
            out.push(ch);
        }
        out.push('"');
    } else {
        out.push_str(val);
    }
}

/// Trigger a browser CSV file download via typed `web_sys` Blob + `<a download>` APIs
/// (zero `document::eval`). No-op on non-WASM targets.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub fn download_csv(filename: &str, csv_content: &str) {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let array = js_sys::Uint8Array::from(csv_content.as_bytes());
    let parts = js_sys::Array::of1(&array.into());
    let bag = web_sys::BlobPropertyBag::new();
    bag.set_type("text/csv;charset=utf-8");
    let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &bag) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Ok(el) = document.create_element("a") {
        if let Ok(anchor) = el.dyn_into::<web_sys::HtmlAnchorElement>() {
            anchor.set_href(&url);
            anchor.set_download(filename);
            anchor.click();
        }
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

/// No-op CSV download helper on non-WASM targets.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub fn download_csv(_filename: &str, _csv_content: &str) {}

/// Compute `(start_idx, end_idx, top_spacer_px, bottom_spacer_px)` for fixed-height row virtualization.
pub fn virtual_window(
    total_rows: usize,
    row_height: f64,
    viewport_height: f64,
    scroll_top: f64,
    overscan: usize,
) -> (usize, usize, f64, f64) {
    let rh = row_height.max(1.0);
    if total_rows == 0 {
        return (0, 0, 0.0, 0.0);
    }
    let first = (scroll_top.max(0.0) / rh).floor() as usize;
    let visible = ((viewport_height.max(rh) / rh).ceil() as usize).saturating_add(1);
    let start = first.saturating_sub(overscan).min(total_rows);
    let end = first
        .saturating_add(visible)
        .saturating_add(overscan)
        .min(total_rows);
    let top_px = start as f64 * rh;
    let bottom_px = (total_rows.saturating_sub(end)) as f64 * rh;
    (start, end, top_px, bottom_px)
}

/// Build engine [`ColumnDef<T>`] entries from [`GridColumn<T>`] definitions.
fn engine_columns<T: 'static>(cols: &[GridColumn<T>]) -> Vec<ColumnDef<T>> {
    cols.iter()
        .map(|c| {
            let mut def = ColumnDef::new(c.key);
            if let Some(sk) = c.sort_key {
                def = def.sortable(sk);
            }
            if let Some(sn) = c.sort_num {
                def = def.sortable_num(sn);
            }
            def
        })
        .collect()
}

/// Construct a [`GridQuery`] from isolated [`QueryModel`], column filters, extra sorts, and columns.
fn build_grid_query<T: 'static>(
    cols: &[GridColumn<T>],
    filters: &HashMap<&'static str, (FilterOp, String)>,
    model: &QueryModel,
    extra_sorts: &[(&'static str, bool)],
) -> GridQuery {
    let mut filter_model = FilterModel::new();
    for (&k, (op, v)) in filters {
        filter_model = filter_model.with(Filter::new(k, op.clone(), v.clone()));
    }
    let mut sort = MultiSort::new();
    if let Some(s) = model.sort.clone() {
        sort = sort.then(s);
    }
    for &(k, asc) in extra_sorts {
        sort = sort.then(if asc { Sort::asc(k) } else { Sort::desc(k) });
    }
    let aggregates = cols
        .iter()
        .filter_map(|c| c.aggregate.map(|a| (c.key.to_string(), a)))
        .collect();
    GridQuery {
        search: model.search.clone(),
        filters: filter_model,
        sort,
        page: model.page,
        page_size: model.page_size,
        aggregates,
    }
}

/// Props for [`Root()`].
#[derive(Props, Clone)]
pub struct RootProps<T: Clone + PartialEq + 'static> {
    /// Dataset rows wrapped in `Rc<[T]>` for O(1) pointer-equality change detection.
    pub rows: Rc<[T]>,
    /// Column definitions controlling sorting, filtering, aggregation, editing, and cell rendering.
    pub columns: Vec<GridColumn<T>>,
    /// Extracts a stable string identifier for each row.
    pub row_id: fn(&T) -> String,
    /// Rows per page (clamped to at least 1).
    #[props(default = 25)]
    pub page_size: usize,
    /// Enable multi-row selection (`aria-multiselectable="true"`).
    #[props(default = false)]
    pub selectable: ReadSignal<bool>,
    /// Optional global search text projection per row.
    #[props(default)]
    pub search_text: Option<fn(&T) -> String>,
    /// Optional `localStorage` persistence key for hidden/pinned/resized column layout.
    #[props(default)]
    pub persist_key: Option<&'static str>,
    /// Optional remote page override for server-driven grids.
    #[props(default)]
    pub remote_page: Option<GridPage<T>>,
    /// Optional callback emitted whenever the query changes in remote mode.
    #[props(default)]
    pub on_query: Option<EventHandler<GridQuery>>,
    /// Additional HTML attributes applied to the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child compound elements (`DataGrid::Toolbar`, `DataGrid::Table`, `DataGrid::Pagination`, etc.).
    pub children: Element,
}

impl<T: Clone + PartialEq + 'static> PartialEq for RootProps<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.rows, &other.rows)
            && self.columns == other.columns
            && self.page_size == other.page_size
            && self.selectable == other.selectable
            && self.persist_key == other.persist_key
            && self.remote_page == other.remote_page
            && self.on_query == other.on_query
            && self.attributes == other.attributes
            && self.children == other.children
    }
}

/// # Root
///
/// The top-level headless `DataGrid` container. Owns query, filter, multi-sort,
/// pagination, selection, column layout persistence, virtualization scroll offset,
/// and keyboard focus state, providing [`DataGridContext`] and [`DataGridRowsContext<T>`].
#[component]
pub fn Root<T: Clone + PartialEq + 'static>(props: RootProps<T>) -> Element {
    let page_size_init = props.page_size.max(1);
    let state = use_signal(move || GridState::new(page_size_init, false));
    let filters = use_signal(HashMap::<&'static str, (FilterOp, String)>::new);
    let extra_sorts = use_signal(Vec::<(&'static str, bool)>::new);
    let collapsed_groups = use_signal(HashSet::<String>::new);
    let scroll_top = use_signal(|| 0.0f64);
    let focus_cell = use_signal(|| None::<(usize, usize)>);
    let kbd_nav = use_signal(|| false);

    // Restore persisted column layout once on mount when `persist_key` is provided.
    let initial_layout = use_hook(|| props.persist_key.and_then(load_layout));
    let hidden_cols = use_signal(|| {
        let mut set = HashSet::<&'static str>::new();
        if let Some(ref lay) = initial_layout {
            for col in &props.columns {
                if lay.hidden.iter().any(|k| k == col.key) {
                    set.insert(col.key);
                }
            }
        }
        set
    });
    let pinned_cols = use_signal(|| {
        let mut set = HashSet::<&'static str>::new();
        if let Some(ref lay) = initial_layout {
            for col in &props.columns {
                if lay.pinned.iter().any(|k| k == col.key) {
                    set.insert(col.key);
                }
            }
        }
        set
    });
    let col_widths = use_signal(|| {
        let mut map = HashMap::<&'static str, f64>::new();
        if let Some(ref lay) = initial_layout {
            for col in &props.columns {
                if let Some((_, px)) = lay.widths.iter().find(|(k, _)| k == col.key) {
                    map.insert(col.key, *px);
                }
            }
        }
        map
    });

    let grid_dom_id = use_signal(|| {
        let id = NEXT_GRID_DOM_ID.fetch_add(1, Ordering::Relaxed);
        format!("dx-grid-{id}")
    });

    // O(1) pointer-equality sync so dataset updates invalidate the page memo without O(N) scans.
    let mut rows_sig = use_signal(|| props.rows.clone());
    if !Rc::ptr_eq(&rows_sig.peek(), &props.rows) {
        rows_sig.set(props.rows.clone());
    }

    let mut cols_sig = use_signal(|| props.columns.clone());
    if *cols_sig.peek() != props.columns {
        cols_sig.set(props.columns.clone());
    }

    let mut remote_sig = use_signal(|| props.remote_page.clone());
    if *remote_sig.peek() != props.remote_page {
        remote_sig.set(props.remote_page.clone());
    }

    // Isolate query-defining fields so selection and view toggles never re-run the pipeline.
    let query_model = use_memo(move || state.read().model().clone());

    let remote_mode = props.on_query.is_some();
    let search_text = props.search_text;
    let page = use_memo(move || {
        if let Some(rp) = remote_sig.read().clone() {
            return rp;
        }
        if remote_mode {
            let m = query_model.read();
            return GridPage {
                rows: Vec::new(),
                total: 0,
                page: m.page,
                page_count: 1,
                aggregates: Vec::new(),
            };
        }
        let cols = cols_sig.read();
        let q = build_grid_query(
            &cols,
            &filters.read(),
            &query_model.read(),
            &extra_sorts.read(),
        );
        let ecols = engine_columns(&cols);
        LocalProvider::new(rows_sig.read().clone(), &ecols)
            .search_opt(search_text)
            .query(&q)
    });

    // Unconditional remote query effect so hook order stays invariant across renders.
    let on_query = props.on_query;
    use_effect(move || {
        let Some(handler) = on_query else {
            return;
        };
        let cols = cols_sig.read();
        let q = build_grid_query(
            &cols,
            &filters.read(),
            &query_model.read(),
            &extra_sorts.read(),
        );
        handler.call(q);
    });

    // Unconditional layout persistence effect (skip initial mount to avoid overwriting persisted layout).
    let persist_key = props.persist_key;
    let mut layout_initialized = use_signal(|| false);
    use_effect(move || {
        let Some(pkey) = persist_key else {
            return;
        };
        let snap =
            GridLayout::from_maps(&hidden_cols.read(), &pinned_cols.read(), &col_widths.read());
        if !*layout_initialized.peek() {
            layout_initialized.set(true);
            return;
        }
        save_layout(pkey, &snap);
    });

    // Unconditional keyboard focus effect for real DOM focus on arrow-key navigation.
    use_effect(move || {
        let active = *focus_cell.read();
        let is_kbd = *kbd_nav.read();
        if is_kbd && active.is_some() {
            focus_kbd_cell_dom(&grid_dom_id.read());
        }
    });

    let row_id = props.row_id;
    let total = use_memo(move || page.read().total);
    let page_index = use_memo(move || page.read().page);
    let page_count = use_memo(move || page.read().page_count.max(1));
    let page_size = use_memo(move || query_model.read().page_size);
    let aggregates = use_memo(move || page.read().aggregates.clone());
    let data_col_count = use_memo(move || {
        let hidden = hidden_cols.read();
        cols_sig
            .read()
            .iter()
            .filter(|c| !hidden.contains(c.key))
            .count()
    });
    let visible_row_ids = use_memo(move || page.read().rows.iter().map(row_id).collect());

    use_context_provider(move || DataGridContext {
        state,
        filters,
        extra_sorts,
        hidden_cols,
        pinned_cols,
        col_widths,
        collapsed_groups,
        scroll_top,
        aggregates,
        total,
        page_index,
        page_count,
        page_size,
        data_col_count,
        selectable: props.selectable,
        visible_row_ids,
        focus_cell,
        kbd_nav,
        grid_dom_id,
    });

    use_context_provider(move || DataGridRowsContext {
        page,
        columns: cols_sig,
    });

    rsx! {
        div {
            "data-slot": "data-grid",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Toolbar()`].
#[derive(Props, Clone, PartialEq)]
pub struct ToolbarProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Toolbar contents (search input, filters, export buttons, etc.).
    pub children: Element,
}

/// # Toolbar
///
/// Layout container for search, filter, and bulk-action controls above the grid.
#[component]
pub fn Toolbar(props: ToolbarProps) -> Element {
    rsx! {
        div {
            role: "toolbar",
            "data-slot": "data-grid-toolbar",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Search()`].
#[derive(Props, Clone, PartialEq)]
pub struct SearchProps {
    /// Placeholder text for the search input.
    #[props(default = "Search...".to_string())]
    pub placeholder: String,
    /// Accessible label for the search input.
    #[props(default = "Search rows".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// # Search
///
/// Controlled global search input wired directly to [`DataGridContext::set_search`].
#[component]
pub fn Search(props: SearchProps) -> Element {
    let mut ctx = use_data_grid_context();
    let value = ctx.search();

    rsx! {
        input {
            r#type: "search",
            "data-slot": "data-grid-search",
            aria_label: "{props.aria_label}",
            placeholder: "{props.placeholder}",
            value: "{value}",
            oninput: move |e: FormEvent| ctx.set_search(e.value()),
            ..props.attributes,
        }
    }
}

/// Props for [`ColumnFilter()`].
#[derive(Props, Clone, PartialEq)]
pub struct ColumnFilterProps {
    /// Target column key to filter.
    pub column_key: &'static str,
    /// Filter operator (defaults to [`FilterOp::Contains`]).
    #[props(default = FilterOp::Contains)]
    pub op: FilterOp,
    /// Placeholder text for the filter input.
    #[props(default = "Filter...".to_string())]
    pub placeholder: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// # ColumnFilter
///
/// Per-column filter input bound directly to [`DataGridContext::set_filter`].
#[component]
pub fn ColumnFilter(props: ColumnFilterProps) -> Element {
    let mut ctx = use_data_grid_context();
    let current = ctx
        .filters
        .read()
        .get(props.column_key)
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    let key = props.column_key;
    let op = props.op.clone();

    rsx! {
        input {
            r#type: "text",
            "data-slot": "data-grid-column-filter",
            aria_label: "Filter {key}",
            placeholder: "{props.placeholder}",
            value: "{current}",
            oninput: move |e: FormEvent| ctx.set_filter(key, op.clone(), e.value()),
            ..props.attributes,
        }
    }
}

/// Props for [`FilterChips()`].
#[derive(Props, Clone, PartialEq)]
pub struct FilterChipsProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// # FilterChips
///
/// Displays removable chips for all active per-column filters plus a "Clear filters" action.
#[component]
pub fn FilterChips(props: FilterChipsProps) -> Element {
    let mut ctx = use_data_grid_context();
    let mut active: Vec<(&'static str, FilterOp, String)> = ctx
        .filters
        .read()
        .iter()
        .map(|(&k, (op, v))| (k, op.clone(), v.clone()))
        .collect();
    if active.is_empty() {
        return rsx! {};
    }
    active.sort_by_key(|(k, _, _)| *k);

    rsx! {
        div {
            "data-slot": "data-grid-filter-chips",
            ..props.attributes,
            for (k , op , v) in active {
                button {
                    key: "{k}",
                    r#type: "button",
                    "data-slot": "data-grid-filter-chip",
                    onclick: move |_| ctx.clear_filter(k),
                    "{k} ({op:?}: {v}) ×"
                }
            }
            button {
                r#type: "button",
                "data-slot": "data-grid-filter-clear",
                onclick: move |_| ctx.clear_filters(),
                "Clear all"
            }
        }
    }
}

/// Props for [`Viewport()`].
#[derive(Props, Clone, PartialEq)]
pub struct ViewportProps {
    /// Optional fixed max-height in pixels when virtualizing rows.
    #[props(default)]
    pub max_height_px: Option<f64>,
    /// Additional HTML attributes applied to the scroll container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Table()`] element.
    pub children: Element,
}

/// # Viewport
///
/// Scroll container that feeds native `scroll_top` into [`DataGridContext`] for
/// [`VirtualBody()`] with `overflow-anchor: none` to prevent browser scroll-anchor loops.
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    let mut ctx = use_data_grid_context();
    let style = props
        .max_height_px
        .map(|h| format!("max-height:{h}px;overflow-y:auto;overflow-anchor:none;"))
        .unwrap_or_default();

    rsx! {
        div {
            "data-slot": "data-grid-viewport",
            style: "{style}",
            onscroll: move |e: ScrollEvent| ctx.scroll_top.set(e.data().scroll_top()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Table()`].
#[derive(Props, Clone, PartialEq)]
pub struct TableProps {
    /// Extra non-data columns (for example, an actions column) included in `aria-colcount`.
    #[props(default = 0)]
    pub extra_columns: usize,
    /// Additional HTML attributes applied to the `<table>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Table sections ([`Header()`], [`Body()`], [`Footer()`]).
    pub children: Element,
}

/// # Table
///
/// Renders the WAI-ARIA `table[role="grid"]` with `aria-rowcount`, `aria-colcount`,
/// `aria-multiselectable`, and keyboard navigation (Arrows, Home, End, Space).
#[component]
pub fn Table(props: TableProps) -> Element {
    let mut ctx = use_data_grid_context();
    let total = *ctx.total.read();
    let selectable = (ctx.selectable)();
    let col_count = *ctx.data_col_count.read() + usize::from(selectable) + props.extra_columns;
    let dom_id = ctx.grid_dom_id.read().clone();

    rsx! {
        table {
            id: "{dom_id}",
            role: "grid",
            "data-slot": "data-grid-table",
            "aria-rowcount": "{total.saturating_add(1)}",
            "aria-colcount": "{col_count}",
            "aria-multiselectable": if selectable { "true" },
            onkeydown: move |e: KeyboardEvent| {
                let Some((r, c)) = *ctx.focus_cell.peek() else {
                    return;
                };
                let max_row = ctx.visible_row_ids.read().len();
                let max_col = *ctx.data_col_count.read();
                if max_row == 0 || max_col == 0 {
                    return;
                }
                match e.key() {
                    Key::Named(NamedKey::ArrowDown) => {
                        e.prevent_default();
                        ctx.kbd_nav.set(true);
                        ctx.focus_cell.set(Some(((r + 1).min(max_row - 1), c)));
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        e.prevent_default();
                        ctx.kbd_nav.set(true);
                        ctx.focus_cell.set(Some((r.saturating_sub(1), c)));
                    }
                    Key::Named(NamedKey::ArrowRight) => {
                        e.prevent_default();
                        ctx.kbd_nav.set(true);
                        ctx.focus_cell.set(Some((r, (c + 1).min(max_col - 1))));
                    }
                    Key::Named(NamedKey::ArrowLeft) => {
                        e.prevent_default();
                        ctx.kbd_nav.set(true);
                        ctx.focus_cell.set(Some((r, c.saturating_sub(1))));
                    }
                    Key::Named(NamedKey::Home) => {
                        e.prevent_default();
                        ctx.kbd_nav.set(true);
                        ctx.focus_cell.set(Some((r, 0)));
                    }
                    Key::Named(NamedKey::End) => {
                        e.prevent_default();
                        ctx.kbd_nav.set(true);
                        ctx.focus_cell.set(Some((r, max_col - 1)));
                    }
                    Key::Character(ref ch) if ch == " " && selectable => {
                        e.prevent_default();
                        let id = ctx.visible_row_ids.read().get(r).cloned();
                        if let Some(id) = id {
                            ctx.toggle_row(&id);
                        }
                    }
                    _ => {}
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header()`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes applied to `<thead>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header rows or [`HeaderCell()`] elements.
    pub children: Element,
}

/// # Header
///
/// Renders the `<thead>` section of the grid.
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! {
        thead {
            "data-slot": "data-grid-header",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`HeaderCell()`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderCellProps {
    /// Optional column key. When paired with `sortable: true`, clicking cycles sort direction.
    #[props(default)]
    pub column_key: Option<&'static str>,
    /// Whether this header cell triggers sorting on click.
    #[props(default = false)]
    pub sortable: bool,
    /// Additional HTML attributes applied to `<th>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header label content.
    pub children: Element,
}

/// # HeaderCell
///
/// Renders a WAI-ARIA `th[role="columnheader"]` with `aria-sort`, pinned/width
/// state attributes, and optional click / Shift+click multi-sort support.
#[component]
pub fn HeaderCell(props: HeaderCellProps) -> Element {
    let mut ctx = use_data_grid_context();
    let sort_dir = props.column_key.and_then(|k| ctx.sort_dir_for(k));
    let is_pinned = props.column_key.is_some_and(|k| ctx.is_column_pinned(k));
    let width_style = props
        .column_key
        .and_then(|k| ctx.column_width(k))
        .map(|w| format!("width:{w}px;min-width:{w}px;"))
        .unwrap_or_default();
    let aria_sort = match sort_dir {
        Some(true) => Some("ascending"),
        Some(false) => Some("descending"),
        None if props.sortable => Some("none"),
        None => None,
    };

    rsx! {
        th {
            role: "columnheader",
            scope: "col",
            style: "{width_style}",
            tabindex: if props.sortable { "0" },
            "data-slot": "data-grid-header-cell",
            "data-sortable": data_flag(props.sortable),
            "data-pinned": data_flag(is_pinned),
            "data-sort": match sort_dir {
                Some(true) => Some("asc"),
                Some(false) => Some("desc"),
                None => None,
            },
            "aria-sort": aria_sort,
            onclick: move |e: MouseEvent| {
                if props.sortable {
                    if let Some(key) = props.column_key {
                        if e.modifiers().shift() {
                            ctx.toggle_multi_sort(key);
                        } else {
                            ctx.toggle_sort(key);
                        }
                    }
                }
            },
            onkeydown: move |e: KeyboardEvent| {
                if props.sortable {
                    if let Some(key) = props.column_key {
                        let is_activate = matches!(e.key(), Key::Named(NamedKey::Enter))
                            || matches!(e.key(), Key::Character(ref ch) if ch == " ");
                        if is_activate {
                            e.prevent_default();
                            if e.modifiers().shift() {
                                ctx.toggle_multi_sort(key);
                            } else {
                                ctx.toggle_sort(key);
                            }
                        }
                    }
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Body()`].
#[derive(Props, Clone, PartialEq)]
pub struct BodyProps {
    /// Additional HTML attributes applied to `<tbody>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// [`Row()`] or [`Empty()`] children.
    pub children: Element,
}

/// # Body
///
/// Renders the `<tbody>` section of the grid.
#[component]
pub fn Body(props: BodyProps) -> Element {
    rsx! {
        tbody {
            "data-slot": "data-grid-body",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`VirtualBody()`].
#[derive(Props, Clone)]
pub struct VirtualBodyProps {
    /// Total rows in the current page to virtualize.
    pub row_count: usize,
    /// Fixed height of every rendered row in pixels.
    #[props(default = 40.0)]
    pub row_height: f64,
    /// Visible viewport height in pixels (matches [`Viewport()`] `max_height_px`).
    #[props(default = 420.0)]
    pub viewport_height: f64,
    /// Number of extra rows rendered above and below the viewport.
    #[props(default = 5)]
    pub overscan: usize,
    /// Column span for top and bottom spacer rows.
    #[props(default = 1)]
    pub col_span: usize,
    /// Renderer invoked only for row indices inside the visible window.
    pub render_row: Callback<usize, Element>,
    /// Additional HTML attributes applied to `<tbody>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

impl PartialEq for VirtualBodyProps {
    fn eq(&self, other: &Self) -> bool {
        self.row_count == other.row_count
            && (self.row_height - other.row_height).abs() < f64::EPSILON
            && (self.viewport_height - other.viewport_height).abs() < f64::EPSILON
            && self.overscan == other.overscan
            && self.col_span == other.col_span
            && self.attributes == other.attributes
    }
}

/// # VirtualBody
///
/// Renders a spacer-windowed `<tbody>` that mounts only visible rows based on
/// [`DataGridContext::scroll_top`], enabling smooth 60fps scrolling over 100k+ rows.
#[component]
pub fn VirtualBody(props: VirtualBodyProps) -> Element {
    let ctx = use_data_grid_context();
    let scroll_top = *ctx.scroll_top.read();
    let (start, end, top_px, bottom_px) = virtual_window(
        props.row_count,
        props.row_height,
        props.viewport_height,
        scroll_top,
        props.overscan,
    );
    let span = props.col_span.max(1);

    rsx! {
        tbody {
            "data-slot": "data-grid-virtual-body",
            "data-virtual-start": "{start}",
            "data-virtual-end": "{end}",
            ..props.attributes,
            if top_px > 0.0 {
                tr {
                    "aria-hidden": "true",
                    "data-slot": "data-grid-spacer-top",
                    style: "height:{top_px}px;",
                    td { colspan: "{span}", style: "padding:0;border:0;" }
                }
            }
            for idx in start..end {
                {props.render_row.call(idx)}
            }
            if bottom_px > 0.0 {
                tr {
                    "aria-hidden": "true",
                    "data-slot": "data-grid-spacer-bottom",
                    style: "height:{bottom_px}px;",
                    td { colspan: "{span}", style: "padding:0;border:0;" }
                }
            }
        }
    }
}

/// Props for [`GroupHeader()`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupHeaderProps {
    /// Stable group key toggled in [`DataGridContext::collapsed_groups`].
    pub group_key: String,
    /// Number of columns to span across the table.
    #[props(default = 1)]
    pub col_span: usize,
    /// Additional HTML attributes applied to `<tr>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Group title / summary content.
    pub children: Element,
}

/// # GroupHeader
///
/// Collapsible group header row with `aria-expanded` state.
#[component]
pub fn GroupHeader(props: GroupHeaderProps) -> Element {
    let mut ctx = use_data_grid_context();
    let collapsed = ctx.is_group_collapsed(&props.group_key);
    let gkey = props.group_key.clone();

    rsx! {
        tr {
            role: "row",
            "data-slot": "data-grid-group-header",
            "data-collapsed": data_flag(collapsed),
            "aria-expanded": if collapsed { "false" } else { "true" },
            onclick: move |_| ctx.toggle_group(&gkey),
            ..props.attributes,
            td {
                colspan: "{props.col_span.max(1)}",
                {props.children}
            }
        }
    }
}

/// Props for [`Row()`].
#[derive(Props, Clone, PartialEq)]
pub struct RowProps {
    /// Stable row identifier used for selection state.
    pub row_id: String,
    /// Zero-based index of this row on the current page (used to compute `aria-rowindex`).
    pub index: usize,
    /// Additional HTML attributes applied to `<tr>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// [`Cell()`] or [`EditableCell()`] children.
    pub children: Element,
}

/// # Row
///
/// Renders a WAI-ARIA `tr[role="row"]` with `aria-rowindex`, `aria-selected`,
/// and `data-selected` state attributes.
#[component]
pub fn Row(props: RowProps) -> Element {
    let ctx = use_data_grid_context();
    let is_selected = ctx.is_selected(&props.row_id);
    let aria_rowindex = (*ctx.page_index.read()) * (*ctx.page_size.read()) + props.index + 2;

    rsx! {
        tr {
            role: "row",
            "data-slot": "data-grid-row",
            "aria-rowindex": "{aria_rowindex}",
            "aria-selected": if is_selected { "true" } else { "false" },
            "data-selected": data_flag(is_selected),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Cell()`].
#[derive(Props, Clone, PartialEq)]
pub struct CellProps {
    /// Zero-based page-relative row coordinate for roving tabindex.
    pub row_index: usize,
    /// Zero-based column coordinate for roving tabindex.
    pub col_index: usize,
    /// Additional HTML attributes applied to `<td>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Cell contents.
    pub children: Element,
}

/// # Cell
///
/// Renders a WAI-ARIA `td[role="gridcell"]` participating in roving-tabindex
/// keyboard navigation.
#[component]
pub fn Cell(props: CellProps) -> Element {
    let mut ctx = use_data_grid_context();
    let is_focused = *ctx.focus_cell.read() == Some((props.row_index, props.col_index));
    let kbd_focused = is_focused && *ctx.kbd_nav.read();
    let tab_index = if is_focused
        || (ctx.focus_cell.read().is_none() && props.row_index == 0 && props.col_index == 0)
    {
        0
    } else {
        -1
    };

    rsx! {
        td {
            role: "gridcell",
            "data-slot": "data-grid-cell",
            "data-kbd-focus": if kbd_focused { "true" },
            tabindex: "{tab_index}",
            onpointerdown: move |_| ctx.kbd_nav.set(false),
            onfocusin: move |_| ctx.focus_cell.set(Some((props.row_index, props.col_index))),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`EditableCell()`].
#[derive(Props, Clone, PartialEq)]
pub struct EditableCellProps {
    /// Stable row identifier passed to `on_commit`.
    pub row_id: String,
    /// Column key passed to `on_commit`.
    pub column_key: &'static str,
    /// Initial text value seeded into the editor input.
    pub value: String,
    /// Zero-based page-relative row coordinate for roving tabindex.
    pub row_index: usize,
    /// Zero-based column coordinate for roving tabindex.
    pub col_index: usize,
    /// Callback fired with `(row_id, column_key, new_value)` when the user commits.
    pub on_commit: EventHandler<(String, &'static str, String)>,
    /// Additional HTML attributes applied to `<td>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Read-only display content shown when not editing.
    pub children: Element,
}

/// # EditableCell
///
/// WAI-ARIA gridcell supporting inline editing: double-click or press `Enter` to
/// edit, press `Enter` or blur to commit, and press `Escape` to cancel.
#[component]
pub fn EditableCell(props: EditableCellProps) -> Element {
    let mut ctx = use_data_grid_context();
    let mut editing = use_signal(|| false);
    let mut draft = use_signal(|| props.value.clone());

    let is_focused = *ctx.focus_cell.read() == Some((props.row_index, props.col_index));
    let kbd_focused = is_focused && *ctx.kbd_nav.read();
    let tab_index = if is_focused
        || (ctx.focus_cell.read().is_none() && props.row_index == 0 && props.col_index == 0)
    {
        0
    } else {
        -1
    };

    let seed_dbl = props.value.clone();
    let seed_key = props.value.clone();
    let rid_blur = props.row_id.clone();
    let rid_key = props.row_id.clone();
    let col_key = props.column_key;

    rsx! {
        td {
            role: "gridcell",
            "data-slot": "data-grid-editable-cell",
            "data-editing": data_flag(*editing.read()),
            "data-kbd-focus": if kbd_focused && !*editing.read() { "true" },
            tabindex: "{tab_index}",
            onpointerdown: move |_| ctx.kbd_nav.set(false),
            onfocusin: move |_| ctx.focus_cell.set(Some((props.row_index, props.col_index))),
            ondoubleclick: move |e: MouseEvent| {
                e.stop_propagation();
                draft.set(seed_dbl.clone());
                editing.set(true);
            },
            onkeydown: move |e: KeyboardEvent| {
                if !*editing.read() && e.key() == Key::Named(NamedKey::Enter) {
                    e.prevent_default();
                    e.stop_propagation();
                    draft.set(seed_key.clone());
                    editing.set(true);
                }
            },
            ..props.attributes,
            if *editing.read() {
                input {
                    r#type: "text",
                    "data-slot": "data-grid-cell-editor",
                    autofocus: true,
                    value: "{draft}",
                    oninput: move |e: FormEvent| draft.set(e.value()),
                    onkeydown: move |e: KeyboardEvent| {
                        e.stop_propagation();
                        match e.key() {
                            Key::Named(NamedKey::Enter) => {
                                e.prevent_default();
                                editing.set(false);
                                props.on_commit.call((rid_key.clone(), col_key, draft.read().clone()));
                            }
                            Key::Named(NamedKey::Escape) => {
                                e.prevent_default();
                                editing.set(false);
                            }
                            _ => {}
                        }
                    },
                    onblur: move |_| {
                        if *editing.read() {
                            editing.set(false);
                            props.on_commit.call((rid_blur.clone(), col_key, draft.read().clone()));
                        }
                    },
                }
            } else {
                {props.children}
            }
        }
    }
}

/// Props for [`Empty()`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyProps {
    /// Number of columns to span across the table.
    #[props(default = 1)]
    pub col_span: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Empty-state message or custom markup.
    pub children: Element,
}

/// # Empty
///
/// Renders a spanning empty-state row when no rows match the active query.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    rsx! {
        tr {
            role: "row",
            "data-slot": "data-grid-empty",
            ..props.attributes,
            td {
                colspan: "{props.col_span.max(1)}",
                {props.children}
            }
        }
    }
}

/// Props for [`Footer()`].
#[derive(Props, Clone, PartialEq)]
pub struct FooterProps {
    /// Additional HTML attributes applied to `<tfoot>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Footer rows (for example, [`TotalsRow()`]).
    pub children: Element,
}

/// # Footer
///
/// Renders the `<tfoot>` section of the grid.
#[component]
pub fn Footer(props: FooterProps) -> Element {
    rsx! {
        tfoot {
            "data-slot": "data-grid-footer",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`TotalsRow()`].
#[derive(Props, Clone, PartialEq)]
pub struct TotalsRowProps {
    /// Ordered visible column keys matching the table columns.
    pub column_keys: Vec<&'static str>,
    /// Leading empty cells (for example, `1` when row selection checkboxes are shown).
    #[props(default = 0)]
    pub leading_cells: usize,
    /// Additional HTML attributes applied to `<tr>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// # TotalsRow
///
/// Renders computed column aggregates (`Sum`, `Avg`, `Min`, `Max`, `Count`) inside [`Footer()`].
#[component]
pub fn TotalsRow(props: TotalsRowProps) -> Element {
    let ctx = use_data_grid_context();

    rsx! {
        tr {
            role: "row",
            "data-slot": "data-grid-totals-row",
            ..props.attributes,
            for idx in 0..props.leading_cells {
                td { key: "lead-{idx}", role: "gridcell" }
            }
            for col_key in props.column_keys.iter().copied() {
                {
                    let label = ctx
                        .aggregate_for(col_key)
                        .map(|v| v.display())
                        .unwrap_or_default();
                    rsx! {
                        td {
                            key: "{col_key}",
                            role: "gridcell",
                            "data-slot": "data-grid-total-cell",
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}

/// Props for [`Pagination()`].
#[derive(Props, Clone, PartialEq)]
pub struct PaginationProps {
    /// Additional HTML attributes applied to the pagination container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom pagination controls; defaults to built-in Prev/Next buttons and status text.
    #[props(default)]
    pub children: Element,
}

/// # Pagination
///
/// Renders accessible pagination controls wired to [`DataGridContext`].
#[component]
pub fn Pagination(props: PaginationProps) -> Element {
    let mut ctx = use_data_grid_context();
    let page_idx = *ctx.page_index.read();
    let page_count = *ctx.page_count.read();
    let total = *ctx.total.read();

    rsx! {
        nav {
            aria_label: "Data grid pagination",
            "data-slot": "data-grid-pagination",
            ..props.attributes,
            if props.children != VNode::empty() {
                {props.children}
            } else {
                span {
                    "data-slot": "data-grid-pagination-status",
                    "Page {page_idx + 1} of {page_count} ({total} rows)"
                }
                button {
                    r#type: "button",
                    "data-slot": "data-grid-pagination-prev",
                    disabled: page_idx == 0,
                    onclick: move |_| ctx.prev_page(),
                    "Previous"
                }
                button {
                    r#type: "button",
                    "data-slot": "data-grid-pagination-next",
                    disabled: page_idx + 1 >= page_count,
                    onclick: move |_| ctx.next_page(),
                    "Next"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, PartialEq)]
    struct RowItem {
        id: u32,
        name: String,
        score: f64,
    }

    #[test]
    fn encode_csv_escapes_commas_and_quotes() {
        let csv = encode_csv(
            &["Name", "Note"],
            &[vec!["Alice, Jr.".into(), "Says \"hi\"".into()]],
        );
        assert_eq!(csv, "Name,Note\n\"Alice, Jr.\",\"Says \"\"hi\"\"\"\n");
    }

    #[test]
    fn virtual_window_computes_exact_spacers() {
        let (start, end, top, bottom) = virtual_window(10_000, 40.0, 400.0, 2000.0, 2);
        assert_eq!(start, 48);
        assert_eq!(end, 63);
        assert_eq!(top, 48.0 * 40.0);
        assert_eq!(bottom, (10_000 - 63) as f64 * 40.0);
    }

    #[test]
    fn data_grid_compound_ssr_renders_wai_aria_and_totals() {
        #[component]
        fn App() -> Element {
            let rows: Rc<[RowItem]> = vec![
                RowItem {
                    id: 1,
                    name: "Alpha".into(),
                    score: 10.0,
                },
                RowItem {
                    id: 2,
                    name: "Beta".into(),
                    score: 20.0,
                },
            ]
            .into();
            let columns = vec![
                GridColumn::new("name", "Name", |r: &RowItem| rsx! { "{r.name}" })
                    .sortable(|r| r.name.clone()),
                GridColumn::new("score", "Score", |r: &RowItem| rsx! { "{r.score}" })
                    .sortable_num(|r| r.score)
                    .aggregate(Aggregate::Sum),
            ];
            rsx! {
                Root::<RowItem> {
                    rows: rows.clone(),
                    columns: columns.clone(),
                    row_id: |r: &RowItem| r.id.to_string(),
                    selectable: true,
                    Toolbar {
                        Search { placeholder: "Filter..." }
                        FilterChips {}
                    }
                    Viewport { max_height_px: 300.0,
                        Table {
                            Header {
                                tr {
                                    role: "row",
                                    HeaderCell { column_key: "name", sortable: true, "Name" }
                                    HeaderCell { column_key: "score", sortable: true, "Score" }
                                }
                            }
                            Body {
                                GroupHeader { group_key: "g1".to_string(), col_span: 3, "Group 1" }
                                Row { row_id: "1".to_string(), index: 0,
                                    Cell { row_index: 0, col_index: 0, "Alpha" }
                                    Cell { row_index: 0, col_index: 1, "10" }
                                }
                            }
                            Footer {
                                TotalsRow {
                                    column_keys: vec!["name", "score"],
                                    leading_cells: 1,
                                }
                            }
                        }
                    }
                    Pagination {}
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"role="grid""#));
        assert!(html.contains(r#"aria-multiselectable="true""#));
        assert!(html.contains(r#"aria-rowcount="3""#));
        assert!(html.contains(r#"aria-colcount="3""#));
        assert!(html.contains(r#"aria-rowindex="2""#));
        assert!(html.contains(r#"aria-sort="none""#));
        assert!(html.contains(r#"aria-expanded="true""#));
        assert!(html.contains("30"));
        assert!(html.contains("Page 1 of 1 (2 rows)"));
    }
}
