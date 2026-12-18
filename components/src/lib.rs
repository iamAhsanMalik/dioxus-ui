#![doc = include_str!("../README.md")]

use dioxus::prelude::*;

mod components;
pub use components::*;

/// The shared theme stylesheet every component's styles build on.
///
/// Include it once at the root of your app:
///
/// ```rust, ignore
/// document::Stylesheet { href: dioxus_components::THEME }
/// ```
pub const THEME: Asset = asset!("/assets/dx-components-theme.css");

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use dioxus::prelude::*;

    use crate::data_grid::{Aggregate, DataGrid, GridColumn};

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
