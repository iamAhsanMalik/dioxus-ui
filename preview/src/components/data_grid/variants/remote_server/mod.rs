use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_components::DataGrid;
use dioxus_components::data_grid::{AggValue, Aggregate, GridColumn, GridPage, GridQuery};

#[derive(Clone, PartialEq)]
struct AuditEvent {
    id: u32,
    actor: String,
    action: String,
    service: String,
    duration_ms: i64,
}

fn server_database() -> Vec<AuditEvent> {
    let actors = ["ahsan@dioxus.dev", "ci-bot@dioxus.dev", "maya@dioxus.dev", "ops@dioxus.dev"];
    let actions = ["deploy.release", "token.rotate", "schema.migrate", "flag.toggle", "cache.purge"];
    let services = ["api-gateway", "billing-worker", "preview-cdn", "auth-edge"];

    (0..120)
        .map(|i| {
            let id = (i + 1) as u32;
            AuditEvent {
                id,
                actor: actors[i % actors.len()].into(),
                action: actions[i % actions.len()].into(),
                service: services[(i / 2) % services.len()].into(),
                duration_ms: 25 + ((i as i64 * 43) % 420),
            }
        })
        .collect()
}

fn execute_remote_query(db: &[AuditEvent], query: &GridQuery) -> GridPage<AuditEvent> {
    let needle = query.search.trim().to_lowercase();
    let mut matching: Vec<AuditEvent> = db
        .iter()
        .filter(|e| {
            needle.is_empty()
                || e.actor.to_lowercase().contains(&needle)
                || e.action.to_lowercase().contains(&needle)
                || e.service.to_lowercase().contains(&needle)
        })
        .cloned()
        .collect();

    if let Some(first) = query.sort.sorts.first() {
        matching.sort_by(|a, b| {
            let ord = match first.key.as_str() {
                "actor" => a.actor.cmp(&b.actor),
                "action" => a.action.cmp(&b.action),
                "service" => a.service.cmp(&b.service),
                "duration" => a.duration_ms.cmp(&b.duration_ms),
                _ => a.id.cmp(&b.id),
            };
            if !first.asc {
                ord.reverse()
            } else {
                ord
            }
        });
    }

    let total = matching.len();
    let page_size = query.page_size.max(1);
    let page_count = total.div_ceil(page_size).max(1);
    let page = query.page.min(page_count.saturating_sub(1));
    let start = page * page_size;
    let end = (start + page_size).min(total);
    let avg_ms = if total > 0 {
        matching.iter().map(|e| e.duration_ms as f64).sum::<f64>() / total as f64
    } else {
        0.0
    };

    GridPage {
        rows: matching[start..end].to_vec(),
        total,
        page,
        page_count,
        aggregates: vec![
            ("id".to_string(), AggValue::Count(total)),
            ("duration".to_string(), AggValue::Number(avg_ms)),
        ],
    }
}

#[component]
pub fn Demo() -> Element {
    let db = use_hook(server_database);
    let mut last_query = use_signal(|| GridQuery {
        search: String::new(),
        filters: Default::default(),
        sort: Default::default(),
        page: 0,
        page_size: 5,
        aggregates: vec![],
    });
    let mut query_count = use_signal(|| 1usize);

    let remote_page = execute_remote_query(&db, &last_query());
    let empty_rows = use_memo(|| Rc::<[AuditEvent]>::from([]));

    let columns = vec![
        GridColumn::new("id", "Event ID", |r: &AuditEvent| {
            rsx! { span { class: "font-mono text-xs tabular-nums text-foreground-muted", "EVT-{r.id:04}" } }
        })
        .sortable_num(|r| r.id as f64)
        .aggregate(Aggregate::Count),
        GridColumn::new("actor", "Actor", |r: &AuditEvent| {
            rsx! { span { class: "text-xs font-medium text-foreground", "{r.actor}" } }
        })
        .sortable(|r| r.actor.clone()),
        GridColumn::new("action", "Action", |r: &AuditEvent| {
            rsx! {
                span { class: "rounded border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground",
                    "{r.action}"
                }
            }
        })
        .sortable(|r| r.action.clone()),
        GridColumn::new("service", "Service", |r: &AuditEvent| {
            rsx! { span { class: "text-xs text-foreground-muted", "{r.service}" } }
        })
        .sortable(|r| r.service.clone()),
        GridColumn::new("duration", "Duration", |r: &AuditEvent| {
            rsx! { span { class: "font-mono text-xs tabular-nums text-foreground", "{r.duration_ms} ms" } }
        })
        .sortable_num(|r| r.duration_ms as f64)
        .aggregate(Aggregate::Avg),
    ];

    let q_snap = last_query();
    let sort_desc = q_snap
        .sort
        .sorts
        .first()
        .map(|s| format!("{} ({})", s.key, if s.asc { "asc" } else { "desc" }))
        .unwrap_or_else(|| "none".to_string());

    rsx! {
        div { class: "flex w-full max-w-6xl flex-col gap-3 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div {
                h3 { class: "text-sm font-semibold text-foreground",
                    "Server-Side Remote Pagination & Query Model"
                }
                p { class: "mt-0.5 text-xs text-foreground-muted",
                    "Drives `remote_page` + `on_query` so sorting, searching, and paging execute on the server while keeping the exact same grid UI."
                }
            }

            div { class: "flex flex-wrap items-center gap-3 rounded-lg border border-border bg-surface-subtle px-3 py-2 font-mono text-[11px] text-foreground-muted",
                span { "queries: {query_count()}" }
                span { "page: {remote_page.page + 1}/{remote_page.page_count}" }
                span { "total: {remote_page.total}" }
                span { "sort: {sort_desc}" }
                if !q_snap.search.is_empty() {
                    span { "search: "{q_snap.search}"" }
                }
            }

            DataGrid::Root::<AuditEvent> {
                rows: empty_rows(),
                columns,
                row_id: |r: &AuditEvent| r.id.to_string(),
                page_size: 5,
                show_totals: true,
                remote_page: Some(remote_page),
                search_text: Some((|r: &AuditEvent| format!("{} {} {}", r.actor, r.action, r.service)) as fn(&AuditEvent) -> String),
                search_placeholder: "Query server audit log (e.g. deploy, billing, ahsan)...".to_string(),
                on_query: move |q: GridQuery| {
                    if q != last_query() {
                        query_count.set(query_count() + 1);
                        last_query.set(q);
                    }
                },
            }
        }
    }
}
