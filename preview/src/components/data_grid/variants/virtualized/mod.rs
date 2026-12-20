use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_components::DataGrid;
use dioxus_components::data_grid::{Aggregate, GridColumn};

#[derive(Clone, PartialEq)]
struct LedgerRow {
    id: u32,
    account: String,
    region: String,
    category: String,
    status: String,
    amount_cents: i64,
    latency_ms: i64,
}

fn build_ledger(count: usize) -> Vec<LedgerRow> {
    let accounts = [
        "Acme Corp",
        "Oxide Cloud",
        "Linear Labs",
        "Vercel Edge",
        "Stripe Billing",
        "Cloudflare Mesh",
        "Supabase Core",
        "Fly Machines",
    ];
    let regions = ["ap-southeast-1", "us-east-1", "eu-central-1", "ap-northeast-1"];
    let categories = ["Compute", "Storage", "Egress", "Inference", "Support"];
    let statuses = ["Settled", "Settled", "Settled", "Pending", "Flagged"];

    (0..count)
        .map(|i| {
            let id = (i + 1) as u32;
            LedgerRow {
                id,
                account: format!("{} #{id:05}", accounts[i % accounts.len()]),
                region: regions[i % regions.len()].into(),
                category: categories[(i / 2) % categories.len()].into(),
                status: statuses[i % statuses.len()].into(),
                amount_cents: 1_250 + ((i as i64 * 7919) % 48_500),
                latency_ms: 14 + ((i as i64 * 37) % 180),
            }
        })
        .collect()
}

#[component]
pub fn Demo() -> Element {
    let mut row_count = use_signal(|| 5_000usize);
    let rows_vec = use_memo(move || Rc::<[LedgerRow]>::from(build_ledger(row_count())));

    let columns = vec![
        GridColumn::new("id", "TXN", |r: &LedgerRow| {
            rsx! {
                span { class: "font-mono text-xs tabular-nums text-foreground-muted", "#{r.id:05}" }
            }
        })
        .sortable_num(|r| r.id as f64)
        .aggregate(Aggregate::Count),
        GridColumn::new("account", "Account", |r: &LedgerRow| {
            rsx! {
                span { class: "text-xs font-medium text-foreground", "{r.account}" }
            }
        })
        .sortable(|r| r.account.clone()),
        GridColumn::new("region", "Region", |r: &LedgerRow| {
            rsx! {
                span { class: "rounded border border-border bg-surface-subtle px-1.5 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "{r.region}"
                }
            }
        })
        .sortable(|r| r.region.clone()),
        GridColumn::new("category", "Category", |r: &LedgerRow| {
            rsx! {
                span { class: "text-xs text-foreground-muted", "{r.category}" }
            }
        })
        .sortable(|r| r.category.clone()),
        GridColumn::new("status", "Status", |r: &LedgerRow| {
            let dot = match r.status.as_str() {
                "Settled" => "bg-[var(--secondary-success-color)]",
                "Pending" => "bg-amber-500",
                _ => "bg-rose-500",
            };
            rsx! {
                span { class: "inline-flex items-center gap-1.5 rounded-full border border-border bg-surface-subtle px-2 py-0.5 text-[11px] font-medium text-foreground",
                    span { class: "h-1.5 w-1.5 rounded-full {dot}" }
                    "{r.status}"
                }
            }
        })
        .sortable(|r| r.status.clone()),
        GridColumn::new("amount", "Amount ($)", |r: &LedgerRow| {
            let dollars = r.amount_cents as f64 / 100.0;
            rsx! {
                span { class: "font-mono text-xs font-semibold tabular-nums text-foreground",
                    "${dollars:.2}"
                }
            }
        })
        .sortable_num(|r| r.amount_cents as f64 / 100.0)
        .aggregate(Aggregate::Sum),
        GridColumn::new("latency", "P95 (ms)", |r: &LedgerRow| {
            rsx! {
                span { class: "font-mono text-xs tabular-nums text-foreground-muted", "{r.latency_ms} ms" }
            }
        })
        .sortable_num(|r| r.latency_ms as f64)
        .aggregate(Aggregate::Avg),
    ];

    rsx! {
        div { class: "flex w-full max-w-6xl flex-col gap-3 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex flex-wrap items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground",
                        "Virtualized High-Volume Ledger"
                    }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Fixed-height spacer virtualization (`virtualize: true`) renders only the visible viewport window while preserving sort, search, and full-dataset aggregates."
                    }
                }
                div { class: "flex items-center rounded-lg border border-border bg-surface-subtle p-0.5 text-xs",
                    for preset in [1_000usize, 5_000usize, 10_000usize] {
                        button {
                            r#type: "button",
                            class: if row_count() == preset { "rounded-md bg-surface px-2.5 py-1 font-mono text-[11px] font-semibold text-foreground shadow-xs" } else { "rounded-md px-2.5 py-1 font-mono text-[11px] text-foreground-muted hover:text-foreground" },
                            onclick: move |_| row_count.set(preset),
                            "{preset} rows"
                        }
                    }
                }
            }

            DataGrid::Root::<LedgerRow> {
                rows: rows_vec(),
                columns,
                row_id: |r: &LedgerRow| r.id.to_string(),
                page_size: 2_500,
                virtualize: true,
                row_height: 40.0,
                viewport_height: 360.0,
                selectable: true,
                show_totals: true,
                export_csv_filename: Some("virtualized-ledger.csv"),
                search_text: Some((|r: &LedgerRow| {
                    format!("{} {} {} {}", r.account, r.region, r.category, r.status)
                }) as fn(&LedgerRow) -> String),
                search_placeholder: "Filter 5,000+ transactions by account, region, or status...".to_string(),
            }
        }
    }
}
