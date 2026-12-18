use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_primitives::DataGrid as DataGridPrimitive;
pub use dioxus_primitives::DataGrid::{
    download_csv, encode_csv, use_data_grid_context, use_data_grid_rows, virtual_window, AggValue,
    Aggregate, CellValue, ColumnDef, DataGridContext, DataGridRowsContext, Filter, FilterModel,
    FilterOp, GridColumn, GridLayout, GridPage, GridQuery, GridState, MultiSort, QueryModel, Sort,
    ViewMode,
};

#[css_module("/src/components/data_grid/style.css")]
pub struct Styles;

/// Props for the styled [`DataGrid()`] component.
#[derive(Props, Clone)]
pub struct DataGridProps<T: Clone + PartialEq + 'static> {
    /// Dataset rows wrapped in `Rc<[T]>` for O(1) change detection.
    pub rows: Rc<[T]>,
    /// Column definitions.
    pub columns: Vec<GridColumn<T>>,
    /// Stable row identifier extractor.
    pub row_id: fn(&T) -> String,
    /// Rows per page.
    #[props(default = 25)]
    pub page_size: usize,
    /// Enable multi-row selection checkboxes.
    #[props(default = false)]
    pub selectable: bool,
    /// Enable fixed-height spacer row virtualization for large pages.
    #[props(default = false)]
    pub virtualize: bool,
    /// Fixed row height in pixels when `virtualize` is enabled.
    #[props(default = 40.0)]
    pub row_height: f64,
    /// Scroll viewport height in pixels when `virtualize` is enabled.
    #[props(default = 420.0)]
    pub viewport_height: f64,
    /// Optional `localStorage` persistence key for column layout.
    #[props(default)]
    pub persist_key: Option<&'static str>,
    /// Optional CSV export filename; when set, displays an "Export CSV" button in the toolbar.
    #[props(default)]
    pub export_csv_filename: Option<&'static str>,
    /// Render footer aggregate totals row when any column defines an [`Aggregate`].
    #[props(default = true)]
    pub show_totals: bool,
    /// Optional callback invoked when an editable cell commits `(row_id, column_key, new_value)`.
    #[props(default)]
    pub on_cell_edit: Option<EventHandler<(String, &'static str, String)>>,
    /// Optional global search projection; when provided, a search input is shown in the toolbar.
    #[props(default)]
    pub search_text: Option<fn(&T) -> String>,
    /// Placeholder text for the toolbar search input.
    #[props(default = "Search...".to_string())]
    pub search_placeholder: String,
    /// Message displayed when no rows match.
    #[props(default = "No rows found.".to_string())]
    pub empty_message: String,
    /// Optional remote page override.
    #[props(default)]
    pub remote_page: Option<GridPage<T>>,
    /// Optional remote query callback.
    #[props(default)]
    pub on_query: Option<EventHandler<GridQuery>>,
    /// Additional HTML attributes applied to the outer container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

impl<T: Clone + PartialEq + 'static> PartialEq for DataGridProps<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.rows, &other.rows)
            && self.columns == other.columns
            && self.page_size == other.page_size
            && self.selectable == other.selectable
            && self.virtualize == other.virtualize
            && (self.row_height - other.row_height).abs() < f64::EPSILON
            && (self.viewport_height - other.viewport_height).abs() < f64::EPSILON
            && self.persist_key == other.persist_key
            && self.export_csv_filename == other.export_csv_filename
            && self.show_totals == other.show_totals
            && self.on_cell_edit == other.on_cell_edit
            && self.search_placeholder == other.search_placeholder
            && self.empty_message == other.empty_message
            && self.remote_page == other.remote_page
            && self.on_query == other.on_query
            && self.attributes == other.attributes
    }
}

/// Styled, accessible DataGrid built on [`dioxus_primitives::DataGrid`].
#[component]
pub fn DataGrid<T: Clone + PartialEq + 'static>(props: DataGridProps<T>) -> Element {
    let show_search = props.search_text.is_some();
    let row_id = props.row_id;

    rsx! {
        DataGridPrimitive::Root::<T> {
            class: Styles::dx_data_grid,
            rows: props.rows,
            columns: props.columns,
            row_id,
            page_size: props.page_size,
            selectable: props.selectable,
            persist_key: props.persist_key,
            search_text: props.search_text,
            remote_page: props.remote_page,
            on_query: props.on_query,
            attributes: props.attributes,
            DataGridInner::<T> {
                row_id,
                selectable: props.selectable,
                virtualize: props.virtualize,
                row_height: props.row_height,
                viewport_height: props.viewport_height,
                show_search,
                show_totals: props.show_totals,
                export_csv_filename: props.export_csv_filename,
                on_cell_edit: props.on_cell_edit,
                search_placeholder: props.search_placeholder,
                empty_message: props.empty_message,
            }
        }
    }
}

#[derive(Props, Clone)]
struct DataGridInnerProps<T: Clone + PartialEq + 'static> {
    row_id: fn(&T) -> String,
    selectable: bool,
    virtualize: bool,
    row_height: f64,
    viewport_height: f64,
    show_search: bool,
    show_totals: bool,
    export_csv_filename: Option<&'static str>,
    on_cell_edit: Option<EventHandler<(String, &'static str, String)>>,
    search_placeholder: String,
    empty_message: String,
}

impl<T: Clone + PartialEq + 'static> PartialEq for DataGridInnerProps<T> {
    fn eq(&self, other: &Self) -> bool {
        self.selectable == other.selectable
            && self.virtualize == other.virtualize
            && (self.row_height - other.row_height).abs() < f64::EPSILON
            && (self.viewport_height - other.viewport_height).abs() < f64::EPSILON
            && self.show_search == other.show_search
            && self.show_totals == other.show_totals
            && self.export_csv_filename == other.export_csv_filename
            && self.on_cell_edit == other.on_cell_edit
            && self.search_placeholder == other.search_placeholder
            && self.empty_message == other.empty_message
    }
}

/// Internal consumer rendering the styled toolbar, table, optional virtualization, and pagination.
#[component]
fn DataGridInner<T: Clone + PartialEq + 'static>(props: DataGridInnerProps<T>) -> Element {
    let DataGridInnerProps {
        row_id,
        selectable,
        virtualize,
        row_height,
        viewport_height,
        show_search,
        show_totals,
        export_csv_filename,
        on_cell_edit,
        search_placeholder,
        empty_message,
    } = props;

    let mut ctx = use_data_grid_context();
    let rows_ctx = use_data_grid_rows::<T>();
    let page = rows_ctx.page.read();
    let all_cols = rows_ctx.columns.read();
    let visible_cols: Vec<GridColumn<T>> = all_cols
        .iter()
        .filter(|c| !ctx.is_column_hidden(c.key))
        .cloned()
        .collect();
    let visible_keys: Vec<&'static str> = visible_cols.iter().map(|c| c.key).collect();
    let has_aggregates = show_totals && visible_cols.iter().any(|c| c.aggregate.is_some());
    let selected_count = ctx.selected_count();
    let total_col_span = visible_cols.len() + usize::from(selectable);
    let page_idx = *ctx.page_index.read();
    let page_count = *ctx.page_count.read();
    let total = *ctx.total.read();
    let has_filters = !ctx.filters.read().is_empty();

    let render_row_at = {
        let rows = page.rows.clone();
        let cols = visible_cols.clone();
        let row_style = if virtualize {
            format!("height:{row_height}px;")
        } else {
            String::new()
        };
        move |row_idx: usize| -> Element {
            let Some(row) = rows.get(row_idx) else {
                return rsx! {};
            };
            let id = row_id(row);
            let id_for_cb = id.clone();
            let is_sel = ctx.is_selected(&id);
            rsx! {
                DataGridPrimitive::Row {
                    key: "{id}",
                    class: Styles::dx_data_grid_row,
                    style: "{row_style}",
                    row_id: id.clone(),
                    index: row_idx,
                    if selectable {
                        td {
                            role: "gridcell",
                            class: "{Styles::dx_data_grid_cell} {Styles::dx_data_grid_select_cell}",
                            input {
                                r#type: "checkbox",
                                aria_label: "Select row",
                                checked: is_sel,
                                onchange: move |_| ctx.toggle_row(&id_for_cb),
                            }
                        }
                    }
                    for (col_idx , col) in cols.iter().enumerate() {
                        if let (Some(seed_fn), Some(commit)) = (col.edit_seed, on_cell_edit) {
                            DataGridPrimitive::EditableCell {
                                key: "{col.key}",
                                class: Styles::dx_data_grid_cell,
                                row_id: id.clone(),
                                column_key: col.key,
                                value: seed_fn(row),
                                row_index: row_idx,
                                col_index: col_idx,
                                on_commit: commit,
                                {(col.render)(row)}
                            }
                        } else {
                            DataGridPrimitive::Cell {
                                key: "{col.key}",
                                class: Styles::dx_data_grid_cell,
                                row_index: row_idx,
                                col_index: col_idx,
                                {(col.render)(row)}
                            }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        if show_search || has_filters || export_csv_filename.is_some() || (selectable && selected_count > 0) {
            DataGridPrimitive::Toolbar { class: Styles::dx_data_grid_toolbar,
                if show_search {
                    DataGridPrimitive::Search {
                        class: Styles::dx_data_grid_search,
                        placeholder: search_placeholder,
                    }
                }
                DataGridPrimitive::FilterChips { class: Styles::dx_data_grid_chips }
                div { class: Styles::dx_data_grid_toolbar_end,
                    if selectable && selected_count > 0 {
                        span { class: Styles::dx_data_grid_selection_badge, "{selected_count} selected" }
                    }
                    if let Some(fname) = export_csv_filename {
                        button {
                            r#type: "button",
                            class: Styles::dx_data_grid_page_btn,
                            onclick: move |_| {
                                let p = rows_ctx.page.read();
                                let c = rows_ctx.columns.read();
                                let headers: Vec<&str> = c.iter().map(|col| col.label).collect();
                                let body: Vec<Vec<String>> = p
                                    .rows
                                    .iter()
                                    .map(|r| {
                                        c.iter()
                                            .map(|col| {
                                                if let Some(f) = col.sort_key {
                                                    f(r)
                                                } else if let Some(f) = col.sort_num {
                                                    f(r).to_string()
                                                } else {
                                                    String::new()
                                                }
                                            })
                                            .collect()
                                    })
                                    .collect();
                                let csv = encode_csv(&headers, &body);
                                download_csv(fname, &csv);
                            },
                            "Export CSV"
                        }
                    }
                }
            }
        }
        DataGridPrimitive::Viewport {
            class: Styles::dx_data_grid_scroll,
            max_height_px: if virtualize { Some(viewport_height) } else { None },
            DataGridPrimitive::Table { class: Styles::dx_data_grid_table,
                DataGridPrimitive::Header { class: Styles::dx_data_grid_header,
                    tr { role: "row",
                        if selectable {
                            th {
                                role: "columnheader",
                                scope: "col",
                                class: "{Styles::dx_data_grid_header_cell} {Styles::dx_data_grid_select_cell}",
                                input {
                                    r#type: "checkbox",
                                    aria_label: "Select all visible rows",
                                    checked: ctx.all_visible_selected(),
                                    onchange: move |_| ctx.toggle_visible_page(),
                                }
                            }
                        }
                        for col in visible_cols.iter() {
                            {
                                let indicator = match ctx.sort_dir_for(col.key) {
                                    Some(true) => " ↑",
                                    Some(false) => " ↓",
                                    None => "",
                                };
                                rsx! {
                                    DataGridPrimitive::HeaderCell {
                                        key: "{col.key}",
                                        class: Styles::dx_data_grid_header_cell,
                                        column_key: col.key,
                                        sortable: col.is_sortable(),
                                        "{col.label}{indicator}"
                                    }
                                }
                            }
                        }
                    }
                }
                if page.rows.is_empty() {
                    DataGridPrimitive::Body {
                        DataGridPrimitive::Empty {
                            class: Styles::dx_data_grid_empty,
                            col_span: total_col_span,
                            "{empty_message}"
                        }
                    }
                } else if virtualize {
                    DataGridPrimitive::VirtualBody {
                        row_count: page.rows.len(),
                        row_height,
                        viewport_height,
                        col_span: total_col_span,
                        render_row: Callback::new(render_row_at),
                    }
                } else {
                    DataGridPrimitive::Body {
                        for row_idx in 0..page.rows.len() {
                            {render_row_at(row_idx)}
                        }
                    }
                }
                if has_aggregates {
                    DataGridPrimitive::Footer { class: Styles::dx_data_grid_totals,
                        DataGridPrimitive::TotalsRow {
                            column_keys: visible_keys,
                            leading_cells: usize::from(selectable),
                        }
                    }
                }
            }
        }
        DataGridPrimitive::Pagination { class: Styles::dx_data_grid_pagination,
            span { "Page {page_idx + 1} of {page_count} ({total} rows)" }
            div { class: Styles::dx_data_grid_pagination_actions,
                button {
                    r#type: "button",
                    class: Styles::dx_data_grid_page_btn,
                    disabled: page_idx == 0,
                    onclick: move |_| ctx.prev_page(),
                    "Previous"
                }
                button {
                    r#type: "button",
                    class: Styles::dx_data_grid_page_btn,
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
    struct DemoRow {
        id: u32,
        name: String,
        qty: i64,
    }

    #[test]
    fn styled_data_grid_renders_virtualized_and_totals_via_ssr() {
        #[component]
        fn App() -> Element {
            let rows: Rc<[DemoRow]> = vec![
                DemoRow {
                    id: 1,
                    name: "Widget".into(),
                    qty: 42,
                },
                DemoRow {
                    id: 2,
                    name: "Gadget".into(),
                    qty: 8,
                },
            ]
            .into();
            let columns = vec![
                GridColumn::new("name", "Name", |r: &DemoRow| rsx! { "{r.name}" })
                    .sortable(|r| r.name.clone())
                    .editable(|r| r.name.clone()),
                GridColumn::new("qty", "Qty", |r: &DemoRow| rsx! { "{r.qty}" })
                    .sortable_num(|r| r.qty as f64)
                    .aggregate(Aggregate::Sum),
            ];
            rsx! {
                DataGrid::<DemoRow> {
                    rows,
                    columns,
                    row_id: |r: &DemoRow| r.id.to_string(),
                    selectable: true,
                    virtualize: true,
                    export_csv_filename: Some("inventory.csv"),
                    search_text: Some((|r: &DemoRow| r.name.clone()) as fn(&DemoRow) -> String),
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"role="grid""#));
        assert!(html.contains(r#"aria-multiselectable="true""#));
        assert!(html.contains("Widget"));
        assert!(html.contains("50"));
        assert!(html.contains("Export CSV"));
    }
}
