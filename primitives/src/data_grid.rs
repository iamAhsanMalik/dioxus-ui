//! Headless compound `DataGrid` primitive powered by `grid-core`, `grid-state`,
//! and `grid-plugin-api`.
//!
//! Provides WAI-ARIA grid semantics (`role="grid"`, `aria-rowcount`, `aria-colcount`,
//! `aria-rowindex`, `aria-selected`, `aria-multiselectable`, `aria-sort`),
//! roving-tabindex keyboard navigation with scoped browser focus, memoized
//! search/filter/multi-sort/pagination, row selection, and zero-`document::eval`
//! CSV export.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus_core::prelude::*;
use dioxus_html::input_data::keyboard_types::{Key, NamedKey};

pub use grid_core::{CellValue, ColumnDef, QueryModel, ResultSet, Sort};
pub use grid_plugin_api::{
    AggValue, Aggregate, DataProvider, Filter, FilterModel, FilterOp, GridPage, GridQuery,
    LocalProvider, MultiSort,
};
pub use grid_state::{GridState, ViewMode};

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
    /// Stable column identifier used for sorting, filtering, and aggregates.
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
}

impl<T: 'static> PartialEq for GridColumn<T> {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
            && self.label == other.label
            && self.aggregate == other.aggregate
            && self.sort_key.is_some() == other.sort_key.is_some()
            && self.sort_num.is_some() == other.sort_num.is_some()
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

    /// Returns `true` if the column can be sorted.
    pub fn is_sortable(&self) -> bool {
        self.sort_key.is_some() || self.sort_num.is_some()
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
    /// Total matching rows across all pages.
    pub total: Memo<usize>,
    /// Zero-based active page index.
    pub page_index: Memo<usize>,
    /// Total page count (at least 1).
    pub page_count: Memo<usize>,
    /// Active page size.
    pub page_size: Memo<usize>,
    /// Number of data columns.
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

    /// Clears all active column filters and resets to page 0.
    pub fn clear_filters(&mut self) {
        self.filters.write().clear();
        self.state.write().set_page(0);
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
    /// Column definitions controlling sorting, filtering, aggregation, and cell rendering.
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
            && self.remote_page == other.remote_page
            && self.on_query == other.on_query
            && self.attributes == other.attributes
            && self.children == other.children
    }
}

/// # Root
///
/// The top-level headless `DataGrid` container. Owns query, filter, multi-sort,
/// pagination, selection, and keyboard focus state, and provides both
/// [`DataGridContext`] and [`DataGridRowsContext<T>`] to descendants.
#[component]
pub fn Root<T: Clone + PartialEq + 'static>(props: RootProps<T>) -> Element {
    let page_size_init = props.page_size.max(1);
    let state = use_signal(move || GridState::new(page_size_init, false));
    let filters = use_signal(HashMap::<&'static str, (FilterOp, String)>::new);
    let extra_sorts = use_signal(Vec::<(&'static str, bool)>::new);
    let focus_cell = use_signal(|| None::<(usize, usize)>);
    let kbd_nav = use_signal(|| false);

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
    let data_col_count = use_memo(move || cols_sig.read().len());
    let visible_row_ids = use_memo(move || page.read().rows.iter().map(row_id).collect());

    use_context_provider(move || DataGridContext {
        state,
        filters,
        extra_sorts,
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
            "aria-rowcount": "{total}",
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
/// Renders a WAI-ARIA `th[role="columnheader"]` with `aria-sort` and optional
/// click / Shift+click multi-sort support.
#[component]
pub fn HeaderCell(props: HeaderCellProps) -> Element {
    let mut ctx = use_data_grid_context();
    let sort_dir = props.column_key.and_then(|k| ctx.sort_dir_for(k));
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
            "data-slot": "data-grid-header-cell",
            "data-sortable": data_flag(props.sortable),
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
    /// [`Cell()`] children.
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
    /// Footer rows (for example, aggregate totals).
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
    fn data_grid_compound_ssr_renders_wai_aria_attributes() {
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
                    .sortable_num(|r| r.score),
            ];
            rsx! {
                Root::<RowItem> {
                    rows: rows.clone(),
                    columns: columns.clone(),
                    row_id: |r: &RowItem| r.id.to_string(),
                    selectable: true,
                    Toolbar {
                        Search { placeholder: "Filter..." }
                    }
                    Table {
                        Header {
                            tr {
                                role: "row",
                                HeaderCell { column_key: "name", sortable: true, "Name" }
                                HeaderCell { column_key: "score", sortable: true, "Score" }
                            }
                        }
                        Body {
                            Row { row_id: "1".to_string(), index: 0,
                                Cell { row_index: 0, col_index: 0, "Alpha" }
                                Cell { row_index: 0, col_index: 1, "10" }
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
        assert!(html.contains(r#"aria-rowcount="2""#));
        assert!(html.contains(r#"aria-colcount="3""#));
        assert!(html.contains(r#"aria-rowindex="2""#));
        assert!(html.contains(r#"aria-sort="none""#));
        assert!(html.contains("Page 1 of 1 (2 rows)"));
    }
}
