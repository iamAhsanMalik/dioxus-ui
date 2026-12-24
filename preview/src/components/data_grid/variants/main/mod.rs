use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_components::DataGrid;
use dioxus_components::data_grid::{Aggregate, GridColumn};
use dioxus_icons::lucide::{
    Columns3, Eye, Funnel, LayoutGrid, Plus, RotateCcw, Star, Table2, Trash2, TrendingUp, X,
};

#[derive(Clone, PartialEq)]
struct TeamMember {
    id: u32,
    name: String,
    email: String,
    role: String,
    department: String,
    status: String,
    location: String,
    rating: u8,
    utilization: i64,
    score: i64,
}

fn base_members() -> Vec<TeamMember> {
    vec![
        TeamMember {
            id: 1,
            name: "Charlie".into(),
            email: "charlie@dioxus.dev".into(),
            role: "Engineer".into(),
            department: "Platform".into(),
            status: "Active".into(),
            location: "Berlin".into(),
            rating: 4,
            utilization: 88,
            score: 85,
        },
        TeamMember {
            id: 2,
            name: "Alice".into(),
            email: "alice@dioxus.dev".into(),
            role: "Designer".into(),
            department: "Design".into(),
            status: "Active".into(),
            location: "London".into(),
            rating: 5,
            utilization: 92,
            score: 95,
        },
        TeamMember {
            id: 3,
            name: "Bob".into(),
            email: "bob@dioxus.dev".into(),
            role: "Product".into(),
            department: "Growth".into(),
            status: "Review".into(),
            location: "Austin".into(),
            rating: 3,
            utilization: 74,
            score: 70,
        },
        TeamMember {
            id: 4,
            name: "Diana".into(),
            email: "diana@dioxus.dev".into(),
            role: "Engineer".into(),
            department: "Runtime".into(),
            status: "Active".into(),
            location: "Toronto".into(),
            rating: 5,
            utilization: 95,
            score: 90,
        },
        TeamMember {
            id: 5,
            name: "Evan".into(),
            email: "evan@dioxus.dev".into(),
            role: "QA".into(),
            department: "Quality".into(),
            status: "On Leave".into(),
            location: "Singapore".into(),
            rating: 4,
            utilization: 60,
            score: 80,
        },
        TeamMember {
            id: 6,
            name: "Fiona".into(),
            email: "fiona@dioxus.dev".into(),
            role: "Ops".into(),
            department: "Cloud".into(),
            status: "Active".into(),
            location: "Kuala Lumpur".into(),
            rating: 5,
            utilization: 86,
            score: 88,
        },
    ]
}

fn generate_dataset(count: usize) -> Vec<TeamMember> {
    let mut rows = base_members();
    if count <= rows.len() {
        return rows;
    }

    let first_names = [
        "Ahsan", "Maya", "Liam", "Nadia", "Omar", "Priya", "Lucas", "Zara", "Noah", "Hana",
        "Tariq", "Sofia", "Kenji", "Amina", "Leo", "Chloe",
    ];
    let roles = ["Engineer", "Product", "QA", "Ops", "Staff Eng", "Analytics"];
    let departments = ["Platform", "Growth", "Runtime", "Quality", "Cloud", "Security"];
    let statuses = ["Active", "Active", "Active", "Review", "On Leave"];
    let locations = [
        "Kuala Lumpur",
        "Berlin",
        "London",
        "Singapore",
        "Toronto",
        "Tokyo",
        "Austin",
        "Amsterdam",
    ];

    for idx in rows.len()..count {
        let id = (idx + 1) as u32;
        let first = first_names[idx % first_names.len()];
        let name = format!("{first} #{id}");
        let role = roles[idx % roles.len()];
        let department = departments[idx % departments.len()];
        let status = statuses[idx % statuses.len()];
        let location = locations[idx % locations.len()];
        let rating = (3 + (idx % 3)) as u8;
        let utilization = 62 + ((idx * 7) % 36) as i64;
        let score = 70 + ((idx * 11) % 30) as i64;

        rows.push(TeamMember {
            id,
            email: format!("{}{}@dioxus.dev", first.to_lowercase(), id),
            name,
            role: role.into(),
            department: department.into(),
            status: status.into(),
            location: location.into(),
            rating,
            utilization,
            score,
        });
    }

    rows
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|part| part.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

fn status_dot_class(status: &str) -> &'static str {
    match status {
        "Active" => "bg-[var(--secondary-success-color)]",
        "Review" => "bg-amber-500",
        _ => "bg-foreground-subtle",
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScoreOp {
    Gte,
    Lte,
    Eq,
}

impl ScoreOp {
    fn label(self) -> &'static str {
        match self {
            Self::Gte => ">=",
            Self::Lte => "<=",
            Self::Eq => "=",
        }
    }
}

#[component]
pub fn Demo() -> Element {
    let mut members = use_signal(base_members);
    let mut dataset_size = use_signal(|| 6usize);
    let mut last_edit = use_signal(String::new);
    let mut event_log = use_signal(|| {
        "Sort a column, open Filters or Columns, double-click Name to edit, or switch to Card view."
            .to_string()
    });
    let mut page_size = use_signal(|| 4usize);
    let mut card_view = use_signal(|| false);

    // Popover panels
    let mut filters_open = use_signal(|| false);
    let mut columns_open = use_signal(|| false);

    // Column visibility toggles
    let mut show_department = use_signal(|| true);
    let mut show_status = use_signal(|| true);
    let mut show_rating = use_signal(|| true);
    let mut show_utilization = use_signal(|| true);
    let mut show_actions = use_signal(|| true);
    let mut show_totals = use_signal(|| true);

    // Per-column filters (Status facets, Department facets, Score numeric operator)
    let mut status_filter = use_signal(Vec::<String>::new);
    let mut dept_filter = use_signal(Vec::<String>::new);
    let mut score_op = use_signal(|| ScoreOp::Gte);
    let mut score_threshold = use_signal(String::new);

    let mut next_id = use_signal(|| 7u32);

    // Apply per-column faceted & numeric filters
    let parsed_score = score_threshold().trim().parse::<i64>().ok();
    let active_statuses = status_filter();
    let active_depts = dept_filter();

    let filtered_list: Vec<TeamMember> = members()
        .into_iter()
        .filter(|m| active_statuses.is_empty() || active_statuses.contains(&m.status))
        .filter(|m| active_depts.is_empty() || active_depts.contains(&m.department))
        .filter(|m| match parsed_score {
            Some(target) => match score_op() {
                ScoreOp::Gte => m.score >= target,
                ScoreOp::Lte => m.score <= target,
                ScoreOp::Eq => m.score == target,
            },
            None => true,
        })
        .collect();

    let active_filter_count =
        active_statuses.len() + active_depts.len() + usize::from(parsed_score.is_some());

    // Live KPI aggregations over currently filtered rows
    let visible_count = filtered_list.len();
    let active_members = filtered_list.iter().filter(|m| m.status == "Active").count();
    let total_score: i64 = filtered_list.iter().map(|m| m.score).sum();
    let avg_score = if visible_count > 0 {
        total_score as f64 / visible_count as f64
    } else {
        0.0
    };
    let avg_rating = if visible_count > 0 {
        filtered_list.iter().map(|m| m.rating as f64).sum::<f64>() / visible_count as f64
    } else {
        0.0
    };
    let avg_util = if visible_count > 0 {
        filtered_list.iter().map(|m| m.utilization).sum::<i64>() as f64 / visible_count as f64
    } else {
        0.0
    };

    let rows: Rc<[TeamMember]> = filtered_list.clone().into();

    let mut columns = vec![
        GridColumn::new("name", "Name", |r: &TeamMember| {
            let badge = initials(&r.name);
            rsx! {
                div { class: "flex items-center gap-2.5",
                    span { class: "flex h-7 w-7 shrink-0 items-center justify-center rounded-full border border-border bg-surface-subtle text-[11px] font-semibold text-foreground",
                        "{badge}"
                    }
                    div { class: "min-w-0",
                        div { class: "truncate text-xs font-semibold text-foreground",
                            "{r.name}"
                        }
                        div { class: "truncate text-[11px] text-foreground-muted",
                            "{r.email}"
                        }
                    }
                }
            }
        })
        .sortable(|r| r.name.clone())
        .editable(|r| r.name.clone()),
        GridColumn::new("role", "Role", |r: &TeamMember| {
            rsx! {
                div { class: "flex flex-col",
                    span { class: "text-xs font-medium text-foreground", "{r.role}" }
                    span { class: "text-[11px] text-foreground-subtle", "{r.location}" }
                }
            }
        })
        .sortable(|r| r.role.clone()),
    ];

    if show_department() {
        columns.push(
            GridColumn::new("department", "Department", |r: &TeamMember| {
                rsx! {
                    span { class: "inline-flex items-center rounded-md border border-border bg-surface-subtle px-2 py-0.5 text-[11px] font-medium text-foreground-muted",
                        "{r.department}"
                    }
                }
            })
            .sortable(|r| r.department.clone()),
        );
    }

    if show_status() {
        columns.push(
            GridColumn::new("status", "Status", |r: &TeamMember| {
                let dot = status_dot_class(&r.status);
                rsx! {
                    span { class: "inline-flex items-center gap-1.5 rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium text-foreground",
                        span { class: "h-1.5 w-1.5 rounded-full {dot}" }
                        "{r.status}"
                    }
                }
            })
            .sortable(|r| r.status.clone()),
        );
    }

    if show_rating() {
        columns.push(
            GridColumn::new("rating", "Rating", |r: &TeamMember| {
                let rating = r.rating;
                rsx! {
                    div {
                        class: "flex items-center gap-0.5",
                        aria_label: "{rating} out of 5 stars",
                        for star_idx in 1..=5u8 {
                            span { class: if star_idx <= rating { "text-amber-500" } else { "text-border-strong" },
                                Star { size: "12" }
                            }
                        }
                    }
                }
            })
            .sortable_num(|r| r.rating as f64)
            .aggregate(Aggregate::Avg),
        );
    }

    if show_utilization() {
        columns.push(
            GridColumn::new("utilization", "Capacity", |r: &TeamMember| {
                let width = format!("width: {}%;", r.utilization.clamp(0, 100));
                rsx! {
                    div { class: "flex items-center gap-2",
                        div { class: "h-1.5 w-14 overflow-hidden rounded-full bg-surface-subtle",
                            div {
                                class: "h-full rounded-full bg-foreground",
                                style: "{width}",
                            }
                        }
                        span { class: "font-mono text-xs tabular-nums text-foreground-muted",
                            "{r.utilization}%"
                        }
                    }
                }
            })
            .sortable_num(|r| r.utilization as f64)
            .aggregate(Aggregate::Avg),
        );
    }

    columns.push(
        GridColumn::new("score", "Score", |r: &TeamMember| {
            rsx! {
                span { class: "font-mono text-xs font-semibold tabular-nums text-foreground",
                    "{r.score}"
                }
            }
        })
        .sortable_num(|r| r.score as f64)
        .aggregate(Aggregate::Sum),
    );

    if show_actions() {
        columns.push(GridColumn::new("actions", "Actions", |r: &TeamMember| {
            let member_name = r.name.clone();
            let member_role = r.role.clone();
            let member_loc = r.location.clone();
            let member_score = r.score;
            rsx! {
                div { class: "flex items-center gap-1",
                    span {
                        class: "inline-flex h-6 w-6 items-center justify-center rounded-md border border-border bg-surface-subtle text-foreground-muted",
                        title: "Inspect {member_name} ({member_role} · {member_loc} · Score {member_score})",
                        Eye { size: "12" }
                    }
                    span {
                        class: "inline-flex h-6 w-6 items-center justify-center rounded-md border border-border bg-surface-subtle text-foreground-muted",
                        title: "Performance score: {member_score}",
                        TrendingUp { size: "12" }
                    }
                }
            }
        }));
    }

    rsx! {
        div { class: "flex w-full max-w-6xl flex-col gap-4 rounded-xl border border-border bg-surface p-5 shadow-sm",
            // Header + dataset scale switcher + quick actions
            div { class: "flex flex-wrap items-start justify-between gap-3",
                div {
                    div { class: "flex items-center gap-2",
                        h3 { class: "text-base font-semibold text-foreground",
                            "Team Directory & Operations"
                        }
                        span { class: "rounded-full border border-border bg-surface-subtle px-2 py-0.5 text-[11px] font-medium text-foreground-muted",
                            "Enterprise Grid"
                        }
                    }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Headless sorting, faceted & numeric column filters, inline editing, keyboard nav, aggregates, card view, and CSV export."
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    // Dataset scale presets (default 6 rows for fast demo & test parity)
                    div { class: "flex items-center rounded-lg border border-border bg-surface-subtle p-0.5 text-xs",
                        for preset in [6usize, 24usize, 100usize] {
                            button {
                                r#type: "button",
                                class: if dataset_size() == preset { "rounded-md bg-surface px-2 py-1 font-mono text-[11px] font-semibold text-foreground shadow-xs" } else { "rounded-md px-2 py-1 font-mono text-[11px] text-foreground-muted hover:text-foreground" },
                                onclick: move |_| {
                                    dataset_size.set(preset);
                                    members.set(generate_dataset(preset));
                                    next_id.set((preset + 1) as u32);
                                    if preset > 6 && page_size() == 4 {
                                        page_size.set(12);
                                    } else if preset == 6 {
                                        page_size.set(4);
                                    }
                                    event_log.set(format!("Loaded {preset}-row dataset"));
                                },
                                "{preset} rows"
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "inline-flex items-center gap-1.5 rounded-md border border-border bg-surface-subtle px-2.5 py-1.5 text-xs font-medium text-foreground transition-colors hover:bg-surface-hover",
                        onclick: move |_| {
                            let id = next_id();
                            next_id.set(id + 1);
                            members.with_mut(|list| {
                                list.push(TeamMember {
                                    id,
                                    name: format!("Member {id}"),
                                    email: format!("member{id}@dioxus.dev"),
                                    role: "Engineer".into(),
                                    department: "Platform".into(),
                                    status: "Active".into(),
                                    location: "Remote".into(),
                                    rating: 4,
                                    utilization: 84,
                                    score: 86,
                                });
                            });
                            event_log.set(format!("Added Member {id} to Platform"));
                        },
                        Plus { size: "13" }
                        "Add member"
                    }
                    button {
                        r#type: "button",
                        class: "inline-flex items-center gap-1.5 rounded-md border border-border bg-surface px-2.5 py-1.5 text-xs font-medium text-foreground-muted transition-colors hover:bg-surface-hover hover:text-foreground",
                        onclick: move |_| {
                            dataset_size.set(6);
                            members.set(base_members());
                            last_edit.set(String::new());
                            status_filter.set(Vec::new());
                            dept_filter.set(Vec::new());
                            score_threshold.set(String::new());
                            page_size.set(4);
                            card_view.set(false);
                            show_department.set(true);
                            show_status.set(true);
                            show_rating.set(true);
                            show_utilization.set(true);
                            show_actions.set(true);
                            show_totals.set(true);
                            next_id.set(7);
                            event_log.set("Reset grid state to default 6-row dataset".to_string());
                        },
                        RotateCcw { size: "13" }
                        "Reset"
                    }
                }
            }

            // Live interaction event banner
            div { class: "flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-surface-subtle px-3 py-2 font-mono text-[11px] text-foreground-muted",
                span { "{event_log()}" }
                if !last_edit().is_empty() {
                    p {
                        class: "rounded border border-border-strong bg-surface px-2 py-0.5 text-foreground",
                        "data-grid-last-edit": "{last_edit()}",
                        "Last edit: {last_edit()}"
                    }
                }
            }

            // Live KPI summary strip
            div { class: "grid grid-cols-2 gap-3 sm:grid-cols-4",
                div { class: "min-w-0 rounded-lg border border-border bg-surface-subtle p-3",
                    span { class: "text-[11px] font-medium text-foreground-muted", style: "white-space: nowrap;", "Visible Rows" }
                    div { class: "mt-1 font-mono text-base font-semibold tabular-nums text-foreground", style: "white-space: nowrap;",
                        "{visible_count} · {active_members} active"
                    }
                }
                div { class: "min-w-0 rounded-lg border border-border bg-surface-subtle p-3",
                    span { class: "text-[11px] font-medium text-foreground-muted", style: "white-space: nowrap;", "Avg Rating" }
                    div { class: "mt-1 flex items-center gap-1.5 font-mono text-base font-semibold tabular-nums text-foreground", style: "white-space: nowrap;",
                        "{avg_rating:.1} / 5"
                        span { class: "text-amber-500", Star { size: "14" } }
                    }
                }
                div { class: "min-w-0 rounded-lg border border-border bg-surface-subtle p-3",
                    span { class: "text-[11px] font-medium text-foreground-muted", style: "white-space: nowrap;", "Avg Capacity" }
                    div { class: "mt-1 font-mono text-base font-semibold tabular-nums text-foreground", style: "white-space: nowrap;",
                        "{avg_util:.0}%"
                    }
                }
                div { class: "min-w-0 rounded-lg border border-border bg-surface-subtle p-3",
                    span { class: "text-[11px] font-medium text-foreground-muted", style: "white-space: nowrap;", "Score (Avg · Sum)" }
                    div { class: "mt-1 font-mono text-base font-semibold tabular-nums text-foreground", style: "white-space: nowrap;",
                        "{avg_score:.1} · {total_score}"
                    }
                }
            }

            // Rich toolbar: Column Filters dropdown, Columns dropdown, Page size, and Table/Card view toggle
            div { class: "relative flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-surface-subtle px-3 py-2",
                div { class: "flex flex-wrap items-center gap-2",
                    // Filters trigger
                    button {
                        r#type: "button",
                        class: if filters_open() || active_filter_count > 0 { "inline-flex items-center gap-1.5 rounded-md border border-border-strong bg-surface px-2.5 py-1 text-xs font-medium text-foreground shadow-xs" } else { "inline-flex items-center gap-1.5 rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground" },
                        onclick: move |_| {
                            let next = !filters_open();
                            filters_open.set(next);
                            if next {
                                columns_open.set(false);
                            }
                        },
                        Funnel { size: "13" }
                        "Filters"
                        if active_filter_count > 0 {
                            span { class: "rounded-full bg-foreground px-1.5 py-0.5 font-mono text-[10px] text-surface",
                                "{active_filter_count}"
                            }
                        }
                    }

                    // Columns visibility trigger
                    button {
                        r#type: "button",
                        class: if columns_open() { "inline-flex items-center gap-1.5 rounded-md border border-border-strong bg-surface px-2.5 py-1 text-xs font-medium text-foreground shadow-xs" } else { "inline-flex items-center gap-1.5 rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground" },
                        onclick: move |_| {
                            let next = !columns_open();
                            columns_open.set(next);
                            if next {
                                filters_open.set(false);
                            }
                        },
                        Columns3 { size: "13" }
                        "Columns"
                    }

                    // Active filter chips inline
                    for st in active_statuses.iter().cloned() {
                        {
                            let st_rm = st.clone();
                            rsx! {
                                span { class: "inline-flex items-center gap-1 rounded-full border border-border bg-surface px-2 py-0.5 text-[11px] font-medium text-foreground",
                                    "Status: {st}"
                                    button {
                                        r#type: "button",
                                        aria_label: "Remove status filter {st}",
                                        class: "text-foreground-muted hover:text-foreground",
                                        onclick: move |_| {
                                            status_filter.with_mut(|v| v.retain(|x| x != &st_rm));
                                        },
                                        X { size: "11" }
                                    }
                                }
                            }
                        }
                    }
                    for dp in active_depts.iter().cloned() {
                        {
                            let dp_rm = dp.clone();
                            rsx! {
                                span { class: "inline-flex items-center gap-1 rounded-full border border-border bg-surface px-2 py-0.5 text-[11px] font-medium text-foreground",
                                    "Dept: {dp}"
                                    button {
                                        r#type: "button",
                                        aria_label: "Remove department filter {dp}",
                                        class: "text-foreground-muted hover:text-foreground",
                                        onclick: move |_| {
                                            dept_filter.with_mut(|v| v.retain(|x| x != &dp_rm));
                                        },
                                        X { size: "11" }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(target) = parsed_score {
                        span { class: "inline-flex items-center gap-1 rounded-full border border-border bg-surface px-2 py-0.5 text-[11px] font-medium text-foreground",
                            "Score {score_op().label()} {target}"
                            button {
                                r#type: "button",
                                aria_label: "Clear score filter",
                                class: "text-foreground-muted hover:text-foreground",
                                onclick: move |_| score_threshold.set(String::new()),
                                X { size: "11" }
                            }
                        }
                    }
                    if active_filter_count > 0 {
                        button {
                            r#type: "button",
                            class: "text-xs font-medium text-foreground-muted underline underline-offset-2 hover:text-foreground",
                            onclick: move |_| {
                                status_filter.set(Vec::new());
                                dept_filter.set(Vec::new());
                                score_threshold.set(String::new());
                                event_log.set("Cleared all column filters".to_string());
                            },
                            "Clear all"
                        }
                    }
                }

                // Right side: page size + Table / Card view switcher
                div { class: "flex items-center gap-2",
                    div { class: "flex items-center gap-1 text-xs",
                        span { class: "text-foreground-muted", "Rows:" }
                        for size in [2usize, 4usize, 6usize, 12usize] {
                            button {
                                r#type: "button",
                                class: if page_size() == size { "rounded-md border border-border-strong bg-surface px-2 py-0.5 font-mono text-[11px] font-semibold text-foreground" } else { "rounded-md border border-border bg-transparent px-2 py-0.5 font-mono text-[11px] text-foreground-muted hover:text-foreground" },
                                onclick: move |_| page_size.set(size),
                                "{size}"
                            }
                        }
                    }
                    div { class: "flex items-center rounded-lg border border-border bg-surface p-0.5",
                        button {
                            r#type: "button",
                            aria_label: "Table view",
                            class: if !card_view() { "inline-flex items-center gap-1 rounded-md bg-surface-subtle px-2 py-1 text-xs font-medium text-foreground" } else { "inline-flex items-center gap-1 rounded-md px-2 py-1 text-xs text-foreground-muted hover:text-foreground" },
                            onclick: move |_| {
                                card_view.set(false);
                                event_log.set("Switched to Table view".to_string());
                            },
                            Table2 { size: "13" }
                        }
                        button {
                            r#type: "button",
                            aria_label: "Card view",
                            class: if card_view() { "inline-flex items-center gap-1 rounded-md bg-surface-subtle px-2 py-1 text-xs font-medium text-foreground" } else { "inline-flex items-center gap-1 rounded-md px-2 py-1 text-xs text-foreground-muted hover:text-foreground" },
                            onclick: move |_| {
                                card_view.set(true);
                                event_log.set("Switched to Card view".to_string());
                            },
                            LayoutGrid { size: "13" }
                        }
                    }
                }
            }

            // Expandable per-column Filters panel (no viewport clipping!)
            if filters_open() {
                div { class: "grid gap-4 rounded-lg border border-border bg-surface-subtle p-4 sm:grid-cols-3",
                    // Faceted Status Filter
                    div { class: "flex flex-col gap-2",
                        span { class: "text-[11px] font-semibold uppercase tracking-wider text-foreground-muted",
                            "Filter · Status"
                        }
                        div { class: "flex flex-wrap gap-1.5",
                            for opt in ["Active", "Review", "On Leave"] {
                                {
                                    let active = active_statuses.iter().any(|s| s == opt);
                                    rsx! {
                                        button {
                                            r#type: "button",
                                            class: if active { "inline-flex items-center gap-1.5 rounded-full border border-border-strong bg-surface px-2.5 py-1 text-xs font-medium text-foreground shadow-xs" } else { "inline-flex items-center gap-1.5 rounded-full border border-border bg-transparent px-2.5 py-1 text-xs text-foreground-muted hover:bg-surface hover:text-foreground" },
                                            onclick: move |_| {
                                                status_filter.with_mut(|v| {
                                                    if let Some(pos) = v.iter().position(|x| x == opt) {
                                                        v.remove(pos);
                                                    } else {
                                                        v.push(opt.to_string());
                                                    }
                                                });
                                                event_log.set(format!("Toggled Status filter: {opt}"));
                                            },
                                            span { class: "h-1.5 w-1.5 rounded-full {status_dot_class(opt)}" }
                                            "{opt}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Faceted Department Filter
                    div { class: "flex flex-col gap-2",
                        span { class: "text-[11px] font-semibold uppercase tracking-wider text-foreground-muted",
                            "Filter · Department"
                        }
                        div { class: "flex flex-wrap gap-1.5",
                            for opt in ["Platform", "Design", "Growth", "Runtime", "Quality", "Cloud"] {
                                {
                                    let active = active_depts.iter().any(|d| d == opt);
                                    rsx! {
                                        button {
                                            r#type: "button",
                                            class: if active { "rounded-md border border-border-strong bg-surface px-2 py-1 text-xs font-medium text-foreground shadow-xs" } else { "rounded-md border border-border bg-transparent px-2 py-1 text-xs text-foreground-muted hover:bg-surface hover:text-foreground" },
                                            onclick: move |_| {
                                                dept_filter.with_mut(|v| {
                                                    if let Some(pos) = v.iter().position(|x| x == opt) {
                                                        v.remove(pos);
                                                    } else {
                                                        v.push(opt.to_string());
                                                    }
                                                });
                                                event_log.set(format!("Toggled Department filter: {opt}"));
                                            },
                                            "{opt}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Numeric Score Filter
                    div { class: "flex flex-col gap-2",
                        span { class: "text-[11px] font-semibold uppercase tracking-wider text-foreground-muted",
                            "Filter · Score"
                        }
                        div { class: "flex items-center gap-1.5",
                            for op in [ScoreOp::Gte, ScoreOp::Lte, ScoreOp::Eq] {
                                button {
                                    r#type: "button",
                                    class: if score_op() == op { "rounded-md border border-border-strong bg-surface px-2 py-1 font-mono text-xs font-semibold text-foreground" } else { "rounded-md border border-border bg-transparent px-2 py-1 font-mono text-xs text-foreground-muted hover:text-foreground" },
                                    onclick: move |_| score_op.set(op),
                                    "{op.label()}"
                                }
                            }
                            input {
                                r#type: "number",
                                class: "w-20 rounded-md border border-border bg-surface px-2 py-1 font-mono text-xs text-foreground outline-none focus:border-border-strong",
                                placeholder: "e.g. 85",
                                value: "{score_threshold()}",
                                oninput: move |evt| score_threshold.set(evt.value()),
                            }
                        }
                    }
                }
            }

            // Expandable Columns visibility panel
            if columns_open() {
                div { class: "flex flex-wrap items-center gap-2 rounded-lg border border-border bg-surface-subtle p-3 text-xs",
                    span { class: "mr-1 font-semibold uppercase tracking-wider text-[11px] text-foreground-muted",
                        "Visible columns:"
                    }
                    for (label , active , toggle) in [
                        ("Department", show_department(), 0u8),
                        ("Status", show_status(), 1u8),
                        ("Rating", show_rating(), 2u8),
                        ("Capacity", show_utilization(), 3u8),
                        ("Actions", show_actions(), 4u8),
                        ("Totals Row", show_totals(), 5u8),
                    ] {
                        button {
                            r#type: "button",
                            class: if active { "rounded-md border border-border-strong bg-surface px-2.5 py-1 text-xs font-medium text-foreground shadow-xs" } else { "rounded-md border border-border bg-transparent px-2.5 py-1 text-xs text-foreground-muted hover:text-foreground" },
                            onclick: move |_| match toggle {
                                0 => show_department.toggle(),
                                1 => show_status.toggle(),
                                2 => show_rating.toggle(),
                                3 => show_utilization.toggle(),
                                4 => show_actions.toggle(),
                                _ => show_totals.toggle(),
                            },
                            "{label}"
                        }
                    }
                }
            }

            // Main view: Table (DataGrid) or Responsive Card Grid
            if card_view() {
                div { class: "flex flex-col gap-3",
                    div { class: "grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3",
                        for member in filtered_list.iter().take(page_size()).cloned() {
                            {
                                let badge = initials(&member.name);
                                let dot = status_dot_class(&member.status);
                                let width = format!("width: {}%;", member.utilization.clamp(0, 100));
                                let view_msg = format!(
                                    "Inspected {} ({} · {}) — Score {}",
                                    member.name, member.role, member.location, member.score
                                );
                                let del_id = member.id;
                                let del_name = member.name.clone();
                                rsx! {
                                    div {
                                        key: "{member.id}",
                                        class: "flex flex-col justify-between gap-3 rounded-xl border border-border bg-surface-subtle p-4",
                                        div { class: "flex items-start justify-between gap-2",
                                            div { class: "flex items-center gap-2.5",
                                                span { class: "flex h-9 w-9 shrink-0 items-center justify-center rounded-full border border-border bg-surface text-xs font-semibold text-foreground",
                                                    "{badge}"
                                                }
                                                div {
                                                    div { class: "text-sm font-semibold text-foreground",
                                                        "{member.name}"
                                                    }
                                                    div { class: "text-xs text-foreground-muted",
                                                        "{member.role} · {member.location}"
                                                    }
                                                }
                                            }
                                            span { class: "inline-flex items-center gap-1.5 rounded-full border border-border bg-surface px-2 py-0.5 text-[11px] font-medium text-foreground",
                                                span { class: "h-1.5 w-1.5 rounded-full {dot}" }
                                                "{member.status}"
                                            }
                                        }
                                        div { class: "flex items-center justify-between text-xs",
                                            div { class: "flex items-center gap-0.5",
                                                for s in 1..=5u8 {
                                                    span { class: if s <= member.rating { "text-amber-500" } else { "text-border-strong" },
                                                        Star { size: "12" }
                                                    }
                                                }
                                            }
                                            span { class: "rounded-md border border-border bg-surface px-2 py-0.5 text-[11px] text-foreground-muted",
                                                "{member.department}"
                                            }
                                        }
                                        div { class: "flex items-center justify-between border-t border-border pt-2.5",
                                            div { class: "flex items-center gap-2",
                                                div { class: "h-1.5 w-16 overflow-hidden rounded-full bg-surface",
                                                    div {
                                                        class: "h-full rounded-full bg-foreground",
                                                        style: "{width}",
                                                    }
                                                }
                                                span { class: "font-mono text-xs text-foreground-muted",
                                                    "{member.utilization}%"
                                                }
                                            }
                                            div { class: "flex items-center gap-1.5",
                                                span { class: "font-mono text-xs font-semibold text-foreground",
                                                    "Score {member.score}"
                                                }
                                                button {
                                                    r#type: "button",
                                                    aria_label: "Inspect {member.name}",
                                                    class: "rounded-md border border-border bg-surface p-1 text-foreground-muted hover:text-foreground",
                                                    onclick: move |_| event_log.set(view_msg.clone()),
                                                    Eye { size: "12" }
                                                }
                                                button {
                                                    r#type: "button",
                                                    aria_label: "Remove {member.name}",
                                                    class: "rounded-md border border-border bg-surface p-1 text-danger hover:bg-surface-hover",
                                                    onclick: move |_| {
                                                        members.with_mut(|list| list.retain(|m| m.id != del_id));
                                                        event_log.set(format!("Removed {del_name}"));
                                                    },
                                                    Trash2 { size: "12" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    // Totals pills in Card view
                    div { class: "flex flex-wrap items-center gap-2 rounded-lg border border-border bg-surface-subtle px-3 py-2 text-xs text-foreground-muted",
                        span { class: "font-semibold uppercase tracking-wider text-[10px]", "Totals" }
                        span { class: "rounded-full border border-border bg-surface px-2.5 py-0.5 font-mono text-[11px] text-foreground",
                            "Avg Rating · {avg_rating:.1}"
                        }
                        span { class: "rounded-full border border-border bg-surface px-2.5 py-0.5 font-mono text-[11px] text-foreground",
                            "Avg Capacity · {avg_util:.0}%"
                        }
                        span { class: "rounded-full border border-border bg-surface px-2.5 py-0.5 font-mono text-[11px] text-foreground",
                            "Total Score · {total_score}"
                        }
                    }
                }
            } else {
                DataGrid::Root::<TeamMember> {
                    rows,
                    columns,
                    row_id: |r: &TeamMember| r.id.to_string(),
                    page_size: page_size(),
                    selectable: true,
                    show_totals: show_totals(),
                    export_csv_filename: Some("team.csv"),
                    search_text: Some((|r: &TeamMember| {
                        format!("{} {} {} {} {}", r.name, r.role, r.department, r.status, r.location)
                    }) as fn(&TeamMember) -> String),
                    search_placeholder: "Search name, role, dept, status, location...".to_string(),
                    on_cell_edit: move |(row_id, col_id, value): (String, &'static str, String)| {
                        last_edit.set(format!("{row_id}:{col_id}={value}"));
                        event_log.set(format!("Inline edited row #{row_id} ({col_id}) → {value}"));
                        if col_id == "name" {
                            if let Ok(id) = row_id.parse::<u32>() {
                                members.with_mut(|list| {
                                    if let Some(item) = list.iter_mut().find(|m| m.id == id) {
                                        item.name = value;
                                    }
                                });
                            }
                        }
                    },
                }
            }

            // Keyboard & interaction guide
            div { class: "flex flex-wrap items-center justify-between gap-2 border-t border-border pt-3 text-xs text-foreground-muted",
                span { "Double-click Name to edit inline · Click headers to sort · Use ↑↓←→ keys to navigate cells" }
                span { class: "font-mono text-[11px] text-foreground-subtle",
                    "dioxus_components::data_grid"
                }
            }
        }
    }
}
