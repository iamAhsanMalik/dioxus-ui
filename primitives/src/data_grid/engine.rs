//! Lean, Dioxus-first data-grid engine: zero-allocation case-insensitive sorting,
//! hoisted per-column filtering, multi-column sort, aggregates, index-based
//! pagination, and interaction state.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::rc::Rc;

use serde::{Deserialize, Serialize};

/// A typed cell value used for sorting, filtering, and aggregation.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum CellValue {
    /// Empty or missing cell (always sorts first).
    Empty,
    /// Boolean value (`false < true`).
    Bool(bool),
    /// Signed 64-bit integer.
    Int(i64),
    /// Floating-point number (`NaN` sorts last and never panics).
    Number(f64),
    /// Text value compared case-insensitively without heap allocation.
    Text(String),
}

impl CellValue {
    /// Extract a numeric value if this cell holds `Int` or finite `Number`.
    pub fn as_f64(&self) -> Option<f64> {
        match *self {
            Self::Int(n) => Some(n as f64),
            Self::Number(f) if !f.is_nan() => Some(f),
            _ => None,
        }
    }

    /// Returns `true` when the cell is empty or contains only whitespace text.
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Text(s) => s.trim().is_empty(),
            _ => false,
        }
    }

    /// Total ordering across variants: `Empty < Bool < Number/Int < Text`.
    fn total_cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Empty, Self::Empty) => Ordering::Equal,
            (Self::Empty, _) => Ordering::Less,
            (_, Self::Empty) => Ordering::Greater,
            (Self::Bool(a), Self::Bool(b)) => a.cmp(b),
            (Self::Int(a), Self::Int(b)) => a.cmp(b),
            (Self::Int(a), Self::Number(b)) => cmp_f64(*a as f64, *b),
            (Self::Number(a), Self::Int(b)) => cmp_f64(*a, *b as f64),
            (Self::Number(a), Self::Number(b)) => cmp_f64(*a, *b),
            (Self::Text(a), Self::Text(b)) => cmp_ignore_case(a, b),
            (a, b) => a.rank().cmp(&b.rank()),
        }
    }

    /// Variant precedence rank for cross-type comparisons.
    fn rank(&self) -> u8 {
        match self {
            Self::Empty => 0,
            Self::Bool(_) => 1,
            Self::Int(_) | Self::Number(_) => 2,
            Self::Text(_) => 3,
        }
    }
}

impl PartialEq for CellValue {
    fn eq(&self, other: &Self) -> bool {
        self.total_cmp(other) == Ordering::Equal
    }
}

impl Eq for CellValue {}

impl PartialOrd for CellValue {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CellValue {
    fn cmp(&self, other: &Self) -> Ordering {
        self.total_cmp(other)
    }
}

/// Total float comparison where `NaN` sorts after all finite numbers.
fn cmp_f64(a: f64, b: f64) -> Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => a.total_cmp(&b),
    }
}

/// Zero-allocation case-insensitive string comparison with an ASCII byte fast path
/// and full Unicode lowercase iterator fallback.
pub(crate) fn cmp_ignore_case(a: &str, b: &str) -> Ordering {
    if a.is_ascii() && b.is_ascii() {
        for (&ab, &bb) in a.as_bytes().iter().zip(b.as_bytes().iter()) {
            let ord = ab.to_ascii_lowercase().cmp(&bb.to_ascii_lowercase());
            if ord != Ordering::Equal {
                return ord;
            }
        }
        return a.len().cmp(&b.len());
    }
    let mut ai = a.chars().flat_map(char::to_lowercase);
    let mut bi = b.chars().flat_map(char::to_lowercase);
    loop {
        match (ai.next(), bi.next()) {
            (Some(ac), Some(bc)) => {
                let ord = ac.cmp(&bc);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
        }
    }
}

/// Case-insensitive substring check without allocating lowercased copies for ASCII.
fn contains_ignore_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    if haystack.is_ascii() && needle.is_ascii() {
        let h = haystack.as_bytes();
        let n = needle.as_bytes();
        if n.len() > h.len() {
            return false;
        }
        return h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n));
    }
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

/// Single-column sort specification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sort {
    /// Column key being sorted.
    pub key: String,
    /// `true` for ascending, `false` for descending.
    pub asc: bool,
}

impl Sort {
    /// Create a sort specification for `key` and direction `asc`.
    pub fn new(key: impl Into<String>, asc: bool) -> Self {
        Self {
            key: key.into(),
            asc,
        }
    }

    /// Create an ascending sort on `key`.
    pub fn asc(key: impl Into<String>) -> Self {
        Self::new(key, true)
    }

    /// Create a descending sort on `key`.
    pub fn desc(key: impl Into<String>) -> Self {
        Self::new(key, false)
    }

    /// Column key being sorted.
    pub fn key(&self) -> &str {
        &self.key
    }
}

/// Complete query-defining state of a grid view (search, primary sort, page, page size).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryModel {
    /// Global search query text.
    pub search: String,
    /// Active primary sort, if any.
    pub sort: Option<Sort>,
    /// Zero-based page index.
    pub page: usize,
    /// Rows per page (clamped to at least 1).
    pub page_size: usize,
}

impl QueryModel {
    /// Create a first-page query model with no search or sort.
    pub fn new(page_size: usize) -> Self {
        Self {
            search: String::new(),
            sort: None,
            page: 0,
            page_size: page_size.max(1),
        }
    }
}

/// Engine column projection definition for row type `T`.
pub struct ColumnDef<T> {
    /// Column identifier matching [`Sort::key`] and [`Filter::key`].
    pub key: &'static str,
    /// Optional text projection for sorting and text filtering.
    pub sort_key: Option<fn(&T) -> String>,
    /// Optional numeric projection for sorting, numeric filtering, and aggregates.
    pub sort_num: Option<fn(&T) -> f64>,
    /// Optional typed [`CellValue`] projection (takes precedence over legacy text/num).
    pub value: Option<fn(&T) -> CellValue>,
}

impl<T> ColumnDef<T> {
    /// Create an engine column definition with no projections attached.
    pub fn new(key: &'static str) -> Self {
        Self {
            key,
            sort_key: None,
            sort_num: None,
            value: None,
        }
    }

    /// Attach a case-insensitive text projection.
    pub fn sortable(mut self, f: fn(&T) -> String) -> Self {
        self.sort_key = Some(f);
        self
    }

    /// Attach a numeric projection.
    pub fn sortable_num(mut self, f: fn(&T) -> f64) -> Self {
        self.sort_num = Some(f);
        self
    }

    /// Attach a typed [`CellValue`] projection.
    pub fn value(mut self, f: fn(&T) -> CellValue) -> Self {
        self.value = Some(f);
        self
    }

    /// Project a row into a [`CellValue`].
    pub fn project(&self, row: &T) -> CellValue {
        if let Some(v) = self.value {
            v(row)
        } else if let Some(n) = self.sort_num {
            CellValue::Number(n(row))
        } else if let Some(s) = self.sort_key {
            CellValue::Text(s(row))
        } else {
            CellValue::Empty
        }
    }
}

/// Supported per-column filter operators.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterOp {
    /// Case-insensitive substring match.
    Contains,
    /// Case-insensitive text equality or numeric equality.
    Equals,
    /// Negation of [`FilterOp::Equals`].
    NotEquals,
    /// Numeric or text strictly greater than.
    GreaterThan,
    /// Numeric or text greater than or equal to.
    GreaterOrEqual,
    /// Numeric or text strictly less than.
    LessThan,
    /// Numeric or text less than or equal to.
    LessOrEqual,
    /// Cell is empty or whitespace-only.
    IsEmpty,
    /// Cell is non-empty.
    IsNotEmpty,
    /// Cell matches any comma-separated value in the filter string.
    In,
}

/// A single column filter predicate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filter {
    /// Target column key.
    pub key: String,
    /// Comparison operator.
    pub op: FilterOp,
    /// Comparison operand (unused for `IsEmpty` / `IsNotEmpty`).
    pub value: String,
}

impl Filter {
    /// Construct a new column filter.
    pub fn new(key: impl Into<String>, op: FilterOp, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            op,
            value: value.into(),
        }
    }

    /// Evaluate this filter against a projected [`CellValue`].
    pub fn matches(&self, cell: &CellValue) -> bool {
        match self.op {
            FilterOp::IsEmpty => cell.is_empty(),
            FilterOp::IsNotEmpty => !cell.is_empty(),
            FilterOp::Contains => {
                let needle = self.value.trim();
                if needle.is_empty() {
                    return true;
                }
                match cell {
                    CellValue::Text(s) => contains_ignore_case(s, needle),
                    CellValue::Int(n) => n.to_string().contains(needle),
                    CellValue::Number(f) => f.to_string().contains(needle),
                    CellValue::Bool(b) => {
                        contains_ignore_case(if *b { "true" } else { "false" }, needle)
                    }
                    CellValue::Empty => false,
                }
            }
            FilterOp::Equals => cell_equals_str(cell, self.value.trim()),
            FilterOp::NotEquals => !cell_equals_str(cell, self.value.trim()),
            FilterOp::GreaterThan => {
                cmp_cell_str(cell, self.value.trim()) == Some(Ordering::Greater)
            }
            FilterOp::GreaterOrEqual => matches!(
                cmp_cell_str(cell, self.value.trim()),
                Some(Ordering::Greater | Ordering::Equal)
            ),
            FilterOp::LessThan => cmp_cell_str(cell, self.value.trim()) == Some(Ordering::Less),
            FilterOp::LessOrEqual => matches!(
                cmp_cell_str(cell, self.value.trim()),
                Some(Ordering::Less | Ordering::Equal)
            ),
            FilterOp::In => self
                .value
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .any(|item| cell_equals_str(cell, item)),
        }
    }
}

/// Compare a [`CellValue`] for equality against a string operand.
fn cell_equals_str(cell: &CellValue, target: &str) -> bool {
    match cell {
        CellValue::Empty => target.is_empty(),
        CellValue::Bool(b) => {
            (target.eq_ignore_ascii_case("true") && *b)
                || (target.eq_ignore_ascii_case("false") && !*b)
        }
        CellValue::Int(n) => target
            .parse::<f64>()
            .map(|t| (*n as f64 - t).abs() <= f64::EPSILON)
            .unwrap_or(false),
        CellValue::Number(f) => target
            .parse::<f64>()
            .map(|t| (*f - t).abs() <= f64::EPSILON)
            .unwrap_or(false),
        CellValue::Text(s) => cmp_ignore_case(s.trim(), target) == Ordering::Equal,
    }
}

/// Compare a [`CellValue`] order against a string operand.
fn cmp_cell_str(cell: &CellValue, target: &str) -> Option<Ordering> {
    match cell {
        CellValue::Int(n) => target.parse::<f64>().ok().map(|t| cmp_f64(*n as f64, t)),
        CellValue::Number(f) => target.parse::<f64>().ok().map(|t| cmp_f64(*f, t)),
        CellValue::Text(s) => Some(cmp_ignore_case(s.trim(), target)),
        CellValue::Bool(b) => {
            if target.eq_ignore_ascii_case("true") {
                Some(b.cmp(&true))
            } else if target.eq_ignore_ascii_case("false") {
                Some(b.cmp(&false))
            } else {
                None
            }
        }
        CellValue::Empty => None,
    }
}

/// Logical combination of per-column [`Filter`] predicates (AND by default).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilterModel {
    /// Active filters.
    pub filters: Vec<Filter>,
    /// When `true`, any matching filter passes (OR); otherwise all must pass (AND).
    pub match_any: bool,
}

impl FilterModel {
    /// Create an empty filter model.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a filter predicate.
    pub fn with(mut self, filter: Filter) -> Self {
        self.filters.push(filter);
        self
    }

    /// Switch this model to OR semantics.
    pub fn any(mut self) -> Self {
        self.match_any = true;
        self
    }

    /// Returns `true` when no filters are active.
    pub fn is_empty(&self) -> bool {
        self.filters.is_empty()
    }
}

/// Ordered multi-column sort chain (left-to-right tie-breaking).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiSort {
    /// Priority-ordered sort clauses.
    pub sorts: Vec<Sort>,
}

impl MultiSort {
    /// Create an empty sort chain.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append a tie-breaker sort clause.
    pub fn then(mut self, sort: Sort) -> Self {
        self.sorts.push(sort);
        self
    }

    /// Returns `true` when no sorts are active.
    pub fn is_empty(&self) -> bool {
        self.sorts.is_empty()
    }
}

/// Column footer aggregate operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Aggregate {
    /// Sum of numeric values.
    Sum,
    /// Arithmetic mean of numeric values.
    Avg,
    /// Minimum numeric value.
    Min,
    /// Maximum numeric value.
    Max,
    /// Count of non-empty values.
    Count,
}

/// Computed aggregate result for a column.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AggValue {
    /// Numeric aggregate result (`Sum`, `Avg`, `Min`, `Max`).
    Number(f64),
    /// Row/cell count (`Count`).
    Count(usize),
    /// No numeric values were available to aggregate.
    Empty,
}

impl AggValue {
    /// Format the aggregate value cleanly for table footer display.
    pub fn display(&self) -> String {
        match *self {
            Self::Count(n) => n.to_string(),
            Self::Number(f) => {
                if !f.is_finite() {
                    "—".to_string()
                } else if (f - f.round()).abs() < 1e-9 && f.abs() <= (i64::MAX as f64) {
                    format!("{}", f.round() as i64)
                } else {
                    format!("{f:.2}")
                }
            }
            Self::Empty => "—".to_string(),
        }
    }
}

/// Full query sent to [`LocalProvider`] or a remote `on_query` handler.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridQuery {
    /// Global search query string.
    pub search: String,
    /// Active per-column filters.
    pub filters: FilterModel,
    /// Active multi-column sort chain.
    pub sort: MultiSort,
    /// Zero-based page index.
    pub page: usize,
    /// Requested page size.
    pub page_size: usize,
    /// Requested footer aggregates `(column_key, Aggregate)`.
    pub aggregates: Vec<(String, Aggregate)>,
}

/// Computed or remote page returned for rendering.
#[derive(Clone, Debug, PartialEq)]
pub struct GridPage<T> {
    /// Rows belonging to the active page.
    pub rows: Vec<T>,
    /// Total matching rows across all pages.
    pub total: usize,
    /// Clamped zero-based active page index.
    pub page: usize,
    /// Total page count (at least 1).
    pub page_count: usize,
    /// Computed column aggregates over the full filtered dataset.
    pub aggregates: Vec<(String, AggValue)>,
}

/// Index-based in-memory query executor over `Rc<[T]>` that clones only the visible page.
pub struct LocalProvider<'c, T> {
    rows: Rc<[T]>,
    columns: &'c [ColumnDef<T>],
    search_text: Option<fn(&T) -> String>,
}

impl<'c, T: Clone> LocalProvider<'c, T> {
    /// Construct a provider over shared rows and column projections.
    pub fn new(rows: Rc<[T]>, columns: &'c [ColumnDef<T>]) -> Self {
        Self {
            rows,
            columns,
            search_text: None,
        }
    }

    /// Attach an optional global search projection function.
    pub fn search_opt(mut self, f: Option<fn(&T) -> String>) -> Self {
        self.search_text = f;
        self
    }

    /// Execute search, hoisted column filters, multi-sort, aggregates, and pagination.
    pub fn query(&self, q: &GridQuery) -> GridPage<T> {
        let mut indices: Vec<usize> = (0..self.rows.len()).collect();

        // 1. Global search
        let needle = q.search.trim();
        if !needle.is_empty() {
            if let Some(proj) = self.search_text {
                indices.retain(|&i| contains_ignore_case(&proj(&self.rows[i]), needle));
            }
        }

        // 2. Per-column filters (hoist column lookup outside the per-row loop)
        if !q.filters.is_empty() {
            let resolved: Vec<(&Filter, &ColumnDef<T>)> = q
                .filters
                .filters
                .iter()
                .filter_map(|f| self.columns.iter().find(|c| c.key == f.key).map(|c| (f, c)))
                .collect();

            if !resolved.is_empty() {
                if q.filters.match_any {
                    indices.retain(|&i| {
                        let row = &self.rows[i];
                        resolved.iter().any(|(f, c)| f.matches(&c.project(row)))
                    });
                } else {
                    indices.retain(|&i| {
                        let row = &self.rows[i];
                        resolved.iter().all(|(f, c)| f.matches(&c.project(row)))
                    });
                }
            }
        }

        // 3. Aggregates over the full filtered set (before pagination)
        let aggregates: Vec<(String, AggValue)> = q
            .aggregates
            .iter()
            .map(|(key, agg)| {
                let Some(col) = self.columns.iter().find(|c| c.key == key.as_str()) else {
                    return (key.clone(), AggValue::Empty);
                };
                let val = compute_aggregate(&self.rows, &indices, col, *agg);
                (key.clone(), val)
            })
            .collect();

        // 4. Multi-column sort (hoist column lookups outside comparator)
        if !q.sort.is_empty() {
            let sort_cols: Vec<(&ColumnDef<T>, bool)> = q
                .sort
                .sorts
                .iter()
                .filter_map(|s| {
                    self.columns
                        .iter()
                        .find(|c| c.key == s.key)
                        .map(|c| (c, s.asc))
                })
                .collect();

            if !sort_cols.is_empty() {
                indices.sort_by(|&ai, &bi| {
                    let ra = &self.rows[ai];
                    let rb = &self.rows[bi];
                    for &(col, asc) in &sort_cols {
                        let ord = col.project(ra).cmp(&col.project(rb));
                        if ord != Ordering::Equal {
                            return if asc { ord } else { ord.reverse() };
                        }
                    }
                    Ordering::Equal
                });
            }
        }

        // 5. Paginate and clone only visible rows
        let total = indices.len();
        let page_size = q.page_size.max(1);
        let page_count = if total == 0 {
            1
        } else {
            total.div_ceil(page_size)
        };
        let page = q.page.min(page_count - 1);
        let start = page.saturating_mul(page_size).min(total);
        let end = start.saturating_add(page_size).min(total);
        let rows = indices[start..end]
            .iter()
            .map(|&i| self.rows[i].clone())
            .collect();

        GridPage {
            rows,
            total,
            page,
            page_count,
            aggregates,
        }
    }
}

/// Compute a single column aggregate over filtered row indices.
fn compute_aggregate<T>(
    rows: &[T],
    indices: &[usize],
    col: &ColumnDef<T>,
    agg: Aggregate,
) -> AggValue {
    if matches!(agg, Aggregate::Count) {
        let count = indices
            .iter()
            .filter(|&&i| !col.project(&rows[i]).is_empty())
            .count();
        return AggValue::Count(count);
    }

    let mut sum = 0.0f64;
    let mut count = 0usize;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;

    for &i in indices {
        if let Some(n) = col.project(&rows[i]).as_f64() {
            sum += n;
            count += 1;
            if n < min {
                min = n;
            }
            if n > max {
                max = n;
            }
        }
    }

    if count == 0 {
        return AggValue::Empty;
    }

    match agg {
        Aggregate::Sum => AggValue::Number(sum),
        Aggregate::Avg => AggValue::Number(sum / count as f64),
        Aggregate::Min => AggValue::Number(min),
        Aggregate::Max => AggValue::Number(max),
        Aggregate::Count => AggValue::Count(count),
    }
}

/// Table vs. card/gallery presentation mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewMode {
    /// Tabular grid view.
    #[default]
    Table,
    /// Card/gallery view.
    Card,
}

impl ViewMode {
    /// Returns `true` when in card view.
    pub fn is_card(self) -> bool {
        matches!(self, Self::Card)
    }
}

/// Interaction state for a grid: query model, row selection set, and view mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridState {
    model: QueryModel,
    selected: HashSet<String>,
    view: ViewMode,
}

impl GridState {
    /// Create a new state with `page_size` and initial view mode.
    pub fn new(page_size: usize, card_default: bool) -> Self {
        Self {
            model: QueryModel::new(page_size),
            selected: HashSet::new(),
            view: if card_default {
                ViewMode::Card
            } else {
                ViewMode::Table
            },
        }
    }

    /// Read-only view of the query-defining fields.
    pub fn model(&self) -> &QueryModel {
        &self.model
    }

    /// Current search string.
    pub fn search(&self) -> &str {
        &self.model.search
    }

    /// Set the search query and reset to page 0.
    pub fn set_search(&mut self, query: impl Into<String>) {
        self.model.search = query.into();
        self.model.page = 0;
    }

    /// Active primary sort, if any.
    pub fn sort(&self) -> Option<Sort> {
        self.model.sort.clone()
    }

    /// Returns `Some(true)` for asc, `Some(false)` for desc, or `None` if `key` is not primary sort.
    pub fn sort_dir_for(&self, key: &str) -> Option<bool> {
        self.model
            .sort
            .as_ref()
            .filter(|s| s.key == key)
            .map(|s| s.asc)
    }

    /// Cycle tri-state sort (`none -> asc -> desc -> none`) on `col` and reset to page 0.
    pub fn toggle_sort(&mut self, col: &str) {
        self.model.sort = match &self.model.sort {
            Some(s) if s.key == col && s.asc => Some(Sort::desc(col)),
            Some(s) if s.key == col => None,
            _ => Some(Sort::asc(col)),
        };
        self.model.page = 0;
    }

    /// Clear active sort and reset to page 0 while preserving search, selection, and view mode.
    pub fn clear_sort(&mut self) {
        self.model.sort = None;
        self.model.page = 0;
    }

    /// Active zero-based page index.
    pub fn page(&self) -> usize {
        self.model.page
    }

    /// Update zero-based page index.
    pub fn set_page(&mut self, page: usize) {
        self.model.page = page;
    }

    /// Active page size.
    pub fn page_size(&self) -> usize {
        self.model.page_size
    }

    /// Update page size (clamped to at least 1) and reset to page 0.
    pub fn set_page_size(&mut self, size: usize) {
        self.model.page_size = size.max(1);
        self.model.page = 0;
    }

    /// Toggle selection of a single row ID.
    pub fn toggle_row(&mut self, id: &str) {
        if !self.selected.remove(id) {
            self.selected.insert(id.to_string());
        }
    }

    /// Returns `true` if `id` is selected.
    pub fn is_selected(&self, id: &str) -> bool {
        self.selected.contains(id)
    }

    /// Select all IDs on the page if any is unselected; otherwise deselect all of them.
    pub fn toggle_page(&mut self, ids: &[String]) {
        if ids.is_empty() {
            return;
        }
        let all = ids.iter().all(|id| self.selected.contains(id));
        if all {
            for id in ids {
                self.selected.remove(id);
            }
        } else {
            for id in ids {
                self.selected.insert(id.clone());
            }
        }
    }

    /// Clear all selected rows.
    pub fn clear_selection(&mut self) {
        self.selected.clear();
    }

    /// Number of selected rows.
    pub fn selection_count(&self) -> usize {
        self.selected.len()
    }

    /// Active presentation view mode.
    pub fn view(&self) -> ViewMode {
        self.view
    }

    /// Switch presentation view mode.
    pub fn set_view(&mut self, view: ViewMode) {
        self.view = view;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    struct Product {
        name: String,
        price: f64,
    }

    #[test]
    fn cell_value_zero_alloc_case_insensitive_and_nan_safe() {
        assert_eq!(
            CellValue::Text("apple".into()).cmp(&CellValue::Text("Banana".into())),
            Ordering::Less
        );
        assert_eq!(
            CellValue::Text("Éclair".into()).cmp(&CellValue::Text("éclair".into())),
            Ordering::Equal
        );
        assert_eq!(
            CellValue::Number(f64::NAN).cmp(&CellValue::Number(10.0)),
            Ordering::Greater
        );
        assert_eq!(CellValue::Empty.cmp(&CellValue::Int(-100)), Ordering::Less);
    }

    #[test]
    fn provider_filters_sorts_aggregates_and_paginates() {
        let rows: Rc<[Product]> = vec![
            Product {
                name: "Zeta".into(),
                price: 30.0,
            },
            Product {
                name: "Alpha".into(),
                price: 10.0,
            },
            Product {
                name: "Beta".into(),
                price: 20.0,
            },
        ]
        .into();
        let cols = [
            ColumnDef::new("name").sortable(|p: &Product| p.name.clone()),
            ColumnDef::new("price").sortable_num(|p: &Product| p.price),
        ];
        let q = GridQuery {
            search: String::new(),
            filters: FilterModel::new().with(Filter::new("price", FilterOp::GreaterOrEqual, "15")),
            sort: MultiSort::new().then(Sort::asc("name")),
            page: 0,
            page_size: 1,
            aggregates: vec![("price".into(), Aggregate::Sum)],
        };
        let page = LocalProvider::new(rows, &cols).query(&q);
        assert_eq!(page.total, 2);
        assert_eq!(page.page_count, 2);
        assert_eq!(page.rows.len(), 1);
        assert_eq!(page.rows[0].name, "Beta");
        assert_eq!(
            page.aggregates,
            vec![("price".into(), AggValue::Number(50.0))]
        );
    }

    #[test]
    fn clear_sort_preserves_search_and_selection() {
        let mut st = GridState::new(10, false);
        st.set_search("alpha");
        st.toggle_row("row-1");
        st.toggle_sort("name");
        st.set_page(2);
        st.clear_sort();
        assert!(st.sort().is_none());
        assert_eq!(st.page(), 0);
        assert_eq!(st.search(), "alpha");
        assert!(st.is_selected("row-1"));
    }
}
