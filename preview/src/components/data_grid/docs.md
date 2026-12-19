DataGrid is a zero-`document::eval` enterprise table with sorting, search filtering, pagination, row selection, keyboard navigation, inline cell editing, column totals, and CSV export.

> Built on the headless `dioxus_primitives::DataGrid` primitive with zero `document::eval` overhead. Style it directly with Tailwind v4 utilities or the bundled theme tokens.

## Import

Install via the CLI (`dx components add data_grid`) and import the component parts:

```rust
use dioxus::prelude::*;
use dioxus_components::data_grid::{DataGrid, CellValue, FilterOp, Aggregate};
```

## Component Structure

```rust
DataGrid::<Row> {
    rows,
    columns,
    row_id: |r: &Row| r.id.to_string(),
    selectable: true,
    page_size: 4,
    export_csv_filename: Some("team.csv"),
}
```

## Component Parts

| Part | Props Type | Description |
| :--- | :--- | :--- |
| `DataGrid` | `DataGridProps` | Styled, accessible DataGrid built on `dioxus_primitives::DataGrid`. |

## Props & API Reference

### `DataGrid`

| Prop | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `rows` | `Rc<[T]>` | `required` | Dataset rows wrapped in `Rc<[T]>` for O(1) change detection. |
| `columns` | `Vec<GridColumn<T>>` | `required` | Column definitions. |
| `row_id` | `fn(&T) -> String` | `required` | Stable row identifier extractor. |
| `page_size` | `usize` | `25` | Rows per page. |
| `selectable` | `bool` | `false` | Enable multi-row selection checkboxes. |
| `virtualize` | `bool` | `false` | Enable fixed-height spacer row virtualization for large pages. |
| `row_height` | `f64` | `40.0` | Fixed row height in pixels when `virtualize` is enabled. |
| `viewport_height` | `f64` | `420.0` | Scroll viewport height in pixels when `virtualize` is enabled. |
| `persist_key` | `Option<&'static str>` | `default` | Optional `localStorage` persistence key for column layout. |
| `export_csv_filename` | `Option<&'static str>` | `default` | Optional CSV export filename; when set, displays an "Export CSV" button in the toolbar. |
| `show_totals` | `bool` | `true` | Render footer aggregate totals row when any column defines an `Aggregate`. |
| `on_cell_edit` | `Option<EventHandler<(String, &'static str, String)>>` | `default` | Optional callback invoked when an editable cell commits `(row_id, column_key, new_value)`. |
| `search_text` | `Option<fn(&T) -> String>` | `default` | Optional global search projection; when provided, a search input is shown in the toolbar. |
| `search_placeholder` | `String` | `"Search..."` | Placeholder text for the toolbar search input. |
| `empty_message` | `String` | `"No rows found."` | Message displayed when no rows match. |
| `remote_page` | `Option<GridPage<T>>` | `default` | Optional remote page override. |
| `on_query` | `Option<EventHandler<GridQuery>>` | `default` | Optional remote query callback. |

### Variants & Enums

| Enum | Values |
| :--- | :--- |
| `CellValue` | `Empty`, `Bool`, `Int`, `Number`, `Text` |
| `FilterOp` | `Contains`, `Equals`, `NotEquals`, `GreaterThan`, `GreaterOrEqual`, `LessThan`, `LessOrEqual`, `IsEmpty`, `IsNotEmpty`, `In` |
| `Aggregate` | `Sum`, `Avg`, `Min`, `Max`, `Count` |
| `AggValue` | `Number`, `Count`, `Empty` |
| `ViewMode` | `Table`, `Card` |

## Styling & Data Attributes

Every interactive state is exposed through semantic `data-*` attributes so you can style transitions and states with Tailwind v4 (`data-[state=open]:...`) or custom CSS:

| Attribute | Description |
| :--- | :--- |
| `data-collapsed` | Present when a collapsible panel, sidebar, or group is collapsed. |
| `data-editing` | Present while an inline cell or field editor is active. |
| `data-kbd-focus` | Present on the cell or item holding keyboard roving focus. |
| `data-pinned` | Present on pinned/sticky columns in DataGrid. |
| `data-selected` | Present when the item, tab, option, or row is selected. |
| `data-sort` | Active sort direction (`asc` or `desc`) on a sortable header. |
| `data-sortable` | Present on headers that support click-to-sort. |
| `data-virtual-end` | State or structural hook `data-virtual-end` applied by the primitive. |
| `data-virtual-start` | State or structural hook `data-virtual-start` applied by the primitive. |

## Accessibility & Keyboard

- **ARIA Roles:** `role="columnheader"`, `role="grid"`, `role="gridcell"`, `role="row"`, `role="toolbar"`
- **ARIA Attributes:** `aria-label`

| Key | Action |
| :--- | :--- |
| `Enter` | Activates the focused control, selects the highlighted item, or commits inline edits. |
| `Space` | Toggles checkboxes/switches, activates buttons, or opens triggers. |
| `Escape` | Closes open popups/dialogs, cancels active edits, and restores trigger focus. |
| `ArrowDown` | Moves roving focus to the next item, row, or menu option. |
| `ArrowUp` | Moves roving focus to the previous item, row, or menu option. |
| `ArrowRight` | Moves focus right, expands branches, or increments numeric controls. |
| `ArrowLeft` | Moves focus left, collapses branches, or decrements numeric controls. |
| `Home` | Jumps focus to the first item or minimum bound. |
| `End` | Jumps focus to the last item or maximum bound. |

## Usage Patterns

- **Tailwind v4 Composition:** Wrap or style any part with `class: "rounded-xl border border-border bg-surface text-foreground"` to stay automatically synced with light/dark mode and accent themes.
- **Headless Mode:** If you want full styling control without bundled CSS, import directly from `dioxus_primitives::DataGrid`.
