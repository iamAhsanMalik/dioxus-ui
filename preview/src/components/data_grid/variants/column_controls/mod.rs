use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_components::DataGrid;
use dioxus_components::data_grid::{Aggregate, GridColumn};

#[derive(Clone, PartialEq)]
struct InventoryItem {
    sku: String,
    product: String,
    warehouse: String,
    stock: i64,
    unit_price: f64,
    reorder_level: i64,
}

fn initial_inventory() -> Vec<InventoryItem> {
    vec![
        InventoryItem {
            sku: "SKU-101".into(),
            product: "Mechanical Keycap Set".into(),
            warehouse: "KL-Central".into(),
            stock: 142,
            unit_price: 49.0,
            reorder_level: 40,
        },
        InventoryItem {
            sku: "SKU-102".into(),
            product: "USB-C PD 100W Cable".into(),
            warehouse: "SG-West".into(),
            stock: 310,
            unit_price: 18.5,
            reorder_level: 80,
        },
        InventoryItem {
            sku: "SKU-103".into(),
            product: "Aluminum Desk Stand".into(),
            warehouse: "KL-Central".into(),
            stock: 28,
            unit_price: 89.0,
            reorder_level: 35,
        },
        InventoryItem {
            sku: "SKU-104".into(),
            product: "Noise-Canceling Boom Mic".into(),
            warehouse: "EU-Berlin".into(),
            stock: 64,
            unit_price: 129.0,
            reorder_level: 25,
        },
        InventoryItem {
            sku: "SKU-105".into(),
            product: "4K Monitor Light Bar".into(),
            warehouse: "SG-West".into(),
            stock: 95,
            unit_price: 74.5,
            reorder_level: 30,
        },
        InventoryItem {
            sku: "SKU-106".into(),
            product: "Ergonomic Wrist Rest".into(),
            warehouse: "KL-Central".into(),
            stock: 19,
            unit_price: 29.0,
            reorder_level: 25,
        },
    ]
}

#[component]
pub fn Demo() -> Element {
    let mut items = use_signal(initial_inventory);
    let mut show_totals = use_signal(|| true);
    let mut edit_log = use_signal(|| {
        "Double-click Product, Stock, or Price cells to edit inline. Layout persists under localStorage key `dx-demo-inventory-grid`."
            .to_string()
    });

    let rows: Rc<[InventoryItem]> = items().into();

    let columns = vec![
        GridColumn::new("sku", "SKU", |r: &InventoryItem| {
            rsx! {
                span { class: "font-mono text-xs font-medium text-foreground-muted", "{r.sku}" }
            }
        })
        .sortable(|r| r.sku.clone())
        .aggregate(Aggregate::Count),
        GridColumn::new("product", "Product (Editable)", |r: &InventoryItem| {
            rsx! {
                span { class: "text-xs font-semibold text-foreground", "{r.product}" }
            }
        })
        .sortable(|r| r.product.clone())
        .editable(|r| r.product.clone()),
        GridColumn::new("warehouse", "Warehouse", |r: &InventoryItem| {
            rsx! {
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 text-[11px] font-medium text-foreground-muted",
                    "{r.warehouse}"
                }
            }
        })
        .sortable(|r| r.warehouse.clone()),
        GridColumn::new("stock", "Stock (Sum)", |r: &InventoryItem| {
            let low = r.stock <= r.reorder_level;
            let cls = if low {
                "font-mono text-xs font-semibold tabular-nums text-rose-500"
            } else {
                "font-mono text-xs font-semibold tabular-nums text-foreground"
            };
            rsx! {
                span { class: "{cls}", "{r.stock}" }
            }
        })
        .sortable_num(|r| r.stock as f64)
        .editable(|r| r.stock.to_string())
        .aggregate(Aggregate::Sum),
        GridColumn::new("unit_price", "Unit Price (Avg)", |r: &InventoryItem| {
            rsx! {
                span { class: "font-mono text-xs tabular-nums text-foreground", "${r.unit_price:.2}" }
            }
        })
        .sortable_num(|r| r.unit_price)
        .editable(|r| format!("{:.2}", r.unit_price))
        .aggregate(Aggregate::Avg),
        GridColumn::new("value", "Inventory Value (Max)", |r: &InventoryItem| {
            let total = r.stock as f64 * r.unit_price;
            rsx! {
                span { class: "font-mono text-xs font-semibold tabular-nums text-foreground",
                    "${total:.2}"
                }
            }
        })
        .sortable_num(|r| r.stock as f64 * r.unit_price)
        .aggregate(Aggregate::Max),
    ];

    rsx! {
        div { class: "flex w-full max-w-6xl flex-col gap-3 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex flex-wrap items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground",
                        "Inline Cell Editing, Persistence & Aggregates"
                    }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Combines `persist_key`, multi-column `editable(...)`, and `Count` / `Sum` / `Avg` / `Max` footer aggregates."
                    }
                }
                div { class: "flex items-center gap-2",
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        onclick: move |_| show_totals.toggle(),
                        if show_totals() { "Hide totals row" } else { "Show totals row" }
                    }
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground",
                        onclick: move |_| {
                            items.set(initial_inventory());
                            edit_log.set("Reset inventory rows to initial values.".to_string());
                        },
                        "Reset"
                    }
                }
            }

            div { class: "rounded-lg border border-border bg-surface-subtle px-3 py-2 font-mono text-[11px] text-foreground-muted",
                "{edit_log()}"
            }

            DataGrid::Root::<InventoryItem> {
                rows,
                columns,
                row_id: |r: &InventoryItem| r.sku.clone(),
                page_size: 6,
                selectable: true,
                show_totals: show_totals(),
                persist_key: Some("dx-demo-inventory-grid"),
                export_csv_filename: Some("inventory.csv"),
                search_text: Some((|r: &InventoryItem| {
                    format!("{} {} {}", r.sku, r.product, r.warehouse)
                }) as fn(&InventoryItem) -> String),
                search_placeholder: "Search SKU, product, or warehouse...".to_string(),
                on_cell_edit: move |(row_id, col_key, new_val): (String, &'static str, String)| {
                    items.with_mut(|list| {
                        if let Some(item) = list.iter_mut().find(|r| r.sku == row_id) {
                            match col_key {
                                "product" => item.product = new_val.clone(),
                                "stock" => {
                                    if let Ok(n) = new_val.trim().parse::<i64>() {
                                        item.stock = n.max(0);
                                    }
                                }
                                "unit_price" => {
                                    if let Ok(v) = new_val.trim().trim_start_matches('$').parse::<f64>() {
                                        item.unit_price = v.max(0.0);
                                    }
                                }
                                _ => {}
                            }
                        }
                    });
                    edit_log.set(format!("Committed {row_id}.{col_key} = {new_val}"));
                },
            }
        }
    }
}
