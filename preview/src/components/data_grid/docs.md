DataGrid is a zero-`document::eval` enterprise table with sorting, search filtering, pagination, row selection, keyboard navigation, inline cell editing, column totals, and CSV export.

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
