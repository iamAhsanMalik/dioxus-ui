use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_primitives::DataGrid as DataGridPrimitive;
pub use dioxus_primitives::DataGrid::{
    download_csv, encode_csv, use_data_grid_context, use_data_grid_rows, AggValue, Aggregate,
    CellValue, ColumnDef, DataGridContext, DataGridRowsContext, DataProvider, Filter, FilterModel,
    FilterOp, GridColumn, GridPage, GridQuery, GridState, MultiSort, QueryModel, ResultSet, Sort,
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
            search_text: props.search_text,
            remote_page: props.remote_page,
            on_query: props.on_query,
            attributes: props.attributes,
            DataGridInner::<T> {
                row_id,
                selectable: props.selectable,
                show_search,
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
    show_search: bool,
    search_placeholder: String,
    empty_message: String,
}

impl<T: Clone + PartialEq + 'static> PartialEq for DataGridInnerProps<T> {
    fn eq(&self, other: &Self) -> bool {
        self.selectable == other.selectable
            && self.show_search == other.show_search
            && self.search_placeholder == other.search_placeholder
            && self.empty_message == other.empty_message
    }
}

/// Internal consumer rendering the styled toolbar, table, and pagination from context.
#[component]
fn DataGridInner<T: Clone + PartialEq + 'static>(props: DataGridInnerProps<T>) -> Element {
    let DataGridInnerProps {
        row_id,
        selectable,
        show_search,
        search_placeholder,
        empty_message,
    } = props;
    let mut ctx = use_data_grid_context();
    let rows_ctx = use_data_grid_rows::<T>();
    let page = rows_ctx.page.read();
    let cols = rows_ctx.columns.read();
    let selected_count = ctx.selected_count();
    let total_col_span = cols.len() + usize::from(selectable);
    let page_idx = *ctx.page_index.read();
    let page_count = *ctx.page_count.read();
    let total = *ctx.total.read();

    rsx! {
        if show_search || (selectable && selected_count > 0) {
            DataGridPrimitive::Toolbar { class: Styles::dx_data_grid_toolbar,
                if show_search {
                    DataGridPrimitive::Search {
                        class: Styles::dx_data_grid_search,
                        placeholder: search_placeholder,
                    }
                }
                if selectable && selected_count > 0 {
                    span { class: Styles::dx_data_grid_selection_badge, "{selected_count} selected" }
                }
            }
        }
        div { class: Styles::dx_data_grid_scroll,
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
                        for col in cols.iter() {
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
                DataGridPrimitive::Body {
                    if page.rows.is_empty() {
                        DataGridPrimitive::Empty {
                            class: Styles::dx_data_grid_empty,
                            col_span: total_col_span,
                            "{empty_message}"
                        }
                    } else {
                        for (row_idx , row) in page.rows.iter().enumerate() {
                            {
                                let id = row_id(row);
                                let id_for_cb = id.clone();
                                let is_sel = ctx.is_selected(&id);
                                rsx! {
                                    DataGridPrimitive::Row {
                                        key: "{id}",
                                        class: Styles::dx_data_grid_row,
                                        row_id: id,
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
    fn styled_data_grid_renders_via_ssr() {
        #[component]
        fn App() -> Element {
            let rows: Rc<[DemoRow]> = vec![DemoRow {
                id: 1,
                name: "Widget".into(),
                qty: 42,
            }]
            .into();
            let columns = vec![
                GridColumn::new("name", "Name", |r: &DemoRow| rsx! { "{r.name}" })
                    .sortable(|r| r.name.clone()),
                GridColumn::new("qty", "Qty", |r: &DemoRow| rsx! { "{r.qty}" })
                    .sortable_num(|r| r.qty as f64),
            ];
            rsx! {
                DataGrid::<DemoRow> {
                    rows,
                    columns,
                    row_id: |r: &DemoRow| r.id.to_string(),
                    selectable: true,
                    search_text: Some((|r: &DemoRow| r.name.clone()) as fn(&DemoRow) -> String),
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { App {} });
        assert!(html.contains(r#"role="grid""#));
        assert!(html.contains(r#"aria-multiselectable="true""#));
        assert!(html.contains("Widget"));
        assert!(html.contains("42"));
    }
}
