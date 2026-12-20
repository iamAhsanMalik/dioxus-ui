DataGrid is a zero-`document::eval` enterprise table with sorting, search filtering, pagination, row selection, keyboard navigation, inline cell editing, fixed-height row virtualization, column totals, server-side remote pagination, and CSV export.

> Built on the headless `dioxus_primitives::DataGrid` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add data_grid`) and import the compound namespace:

```rust
use dioxus::prelude::*;
use dioxus_components::DataGrid;
use dioxus_components::data_grid::{Aggregate, GridColumn, GridPage, GridQuery};
```

## Component Structure

```rust
DataGrid::Root::<Row> {
    rows,
    columns,
    row_id: |r: &Row| r.id.to_string(),
    selectable: true,
    page_size: 25,
    virtualize: true,
    row_height: 40.0,
    viewport_height: 360.0,
    persist_key: Some("my-grid-layout"),
    export_csv_filename: Some("team.csv"),
    search_text: Some(|r: &Row| format!("{} {}", r.name, r.role)),
    on_cell_edit: move |(row_id, col, value)| { /* persist edit */ },
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `DataGrid::Root` | `DataGridProps<T>` | Styled, accessible DataGrid built on `dioxus_primitives::DataGrid`. |

## Props & API Reference

### `DataGrid::Root`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `rows` | `Rc<[T]>` | `required` | Dataset rows wrapped in `Rc<[T]>` for O(1) change detection. |
| `columns` | `Vec<GridColumn<T>>` | `required` | Column definitions built with `GridColumn::new(...)`. |
| `row_id` | `fn(&T) -> String` | `required` | Stable row identifier extractor. |
| `page_size` | `usize` | `25` | Rows per page. |
| `selectable` | `bool` | `false` | Enable multi-row selection checkboxes. |
| `virtualize` | `bool` | `false` | Enable fixed-height spacer row virtualization for large pages. |
| `row_height` | `f64` | `40.0` | Fixed row height in pixels when `virtualize` is enabled. |
| `viewport_height` | `f64` | `420.0` | Scroll viewport height in pixels when `virtualize` is enabled. |
| `persist_key` | `Option<&'static str>` | `None` | Optional `localStorage` persistence key for column layout. |
| `export_csv_filename` | `Option<&'static str>` | `None` | Optional CSV export filename; displays an "Export CSV" button in the toolbar. |
| `show_totals` | `bool` | `true` | Render footer aggregate totals row when any column defines an `Aggregate`. |
| `on_cell_edit` | `Option<EventHandler<(String, &'static str, String)>>` | `None` | Callback invoked when an editable cell commits `(row_id, column_key, new_value)`. |
| `search_text` | `Option<fn(&T) -> String>` | `None` | Global search projection; displays a search input in the toolbar when set. |
| `search_placeholder` | `String` | `"Search..."` | Placeholder text for the toolbar search input. |
| `empty_message` | `String` | `"No rows found."` | Message displayed when no rows match. |
| `remote_page` | `Option<GridPage<T>>` | `None` | Server-computed page override for remote pagination. |
| `on_query` | `Option<EventHandler<GridQuery>>` | `None` | Callback emitted whenever search, sort, or page changes. |

### `GridColumn<T>` Builders

| Method | Description |
| :--- | :--- |
| `GridColumn::new(key, header, render)` | Creates a column with a custom RSX cell renderer. |
| `.sortable(\|r\| r.field.clone())` | Enables lexicographical click-to-sort on string columns. |
| `.sortable_num(\|r\| r.amount)` | Enables numeric click-to-sort and numeric aggregation. |
| `.editable(\|r\| r.field.clone())` | Enables double-click / Enter inline cell editing. |
| `.aggregate(Aggregate::Sum)` | Adds a footer aggregate (`Sum`, `Avg`, `Min`, `Max`, or `Count`). |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `CellValue` | `Empty`, `Bool`, `Int`, `Number`, `Text` |
| `FilterOp` | `Contains`, `Equals`, `NotEquals`, `GreaterThan`, `GreaterOrEqual`, `LessThan`, `LessOrEqual`, `IsEmpty`, `IsNotEmpty`, `In` |
| `Aggregate` | `Sum`, `Avg`, `Min`, `Max`, `Count` |
| `AggValue` | `Number`, `Count`, `Empty` |
| `ViewMode` | `Table`, `Card` |

## Included Examples

- **Main (`Enterprise Grid`)**: Faceted Status & Department filters, numeric Score filter, column visibility panel, inline Name editing, Table/Card view toggle, live KPI strip, and CSV export.
- **Virtualized (`10,000-Row Ledger`)**: High-volume `virtualize: true` dataset switcher (`1,000` / `5,000` / `10,000` rows) with fixed-height spacer rows and live `Count` / `Sum` / `Avg` aggregates.
- **Column Controls (`Inventory & Inline Edits`)**: Multi-column inline editing (Product, Stock, Unit Price), `localStorage` layout persistence (`persist_key`), and all footer aggregates.
- **Remote Server (`Server-Side Pagination`)**: `remote_page` + `on_query` integration with live `GridQuery` inspector for backend-driven sorting, searching, and paging.

## Styling & Data Attributes

| Attribute | Description |
| :--- | :--- |
| `data-collapsed` | Present when a collapsible group is collapsed. |
| `data-editing` | Present while an inline cell editor is active. |
| `data-kbd-focus` | Present on the cell holding keyboard roving focus. |
| `data-pinned` | Present on pinned columns. |
| `data-selected` | Present when a row is selected. |
| `data-sort` | Active sort direction (`asc` or `desc`) on a sortable header. |
| `data-sortable` | Present on headers that support click-to-sort. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="grid"`, `role="row"`, `role="columnheader"`, `role="gridcell"`, `role="toolbar"`
- **ARIA Attributes:** `aria-multiselectable`, `aria-selected`, `aria-sort`, `aria-label`

| Key | Action |
| :--- | :--- |
| `ArrowUp` / `ArrowDown` / `ArrowLeft` / `ArrowRight` | Roving focus across grid cells. |
| `Home` / `End` | Jump to start or end of the current row. |
| `Enter` | Commit inline edit or activate focused header/control. |
| `Escape` | Cancel an active inline edit and restore focus. |
| `Space` | Toggle row selection checkbox. |
