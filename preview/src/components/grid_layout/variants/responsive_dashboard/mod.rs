use dioxus::prelude::*;
use dioxus_components::GridLayout;
use dioxus_components::grid_layout::GridItemRect;

#[component]
pub fn Demo() -> Element {
    let mut locked = use_signal(|| false);
    let initial_items = vec![
        GridItemRect::new("latency", 1, 1, 6, 2),
        GridItemRect::new("throughput", 7, 1, 6, 2),
        GridItemRect::new("uptime", 1, 3, 4, 2),
        GridItemRect::new("alerts", 5, 3, 8, 2),
    ];
    let mut layout_state = use_signal(move || initial_items.clone());

    rsx! {
        div {
            id: "w3-grid-layout-root",
            class: "w-full max-w-4xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground",
                        "12-Column Operations Dashboard"
                    }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Move or resize widgets using arrow keys on their handles, or lock the layout."
                    }
                }
                button {
                    r#type: "button",
                    class: if locked() { "rounded-md border border-border-strong bg-surface-elevated px-3 py-1 text-xs font-medium text-foreground" } else { "rounded-md border border-border bg-surface-subtle px-3 py-1 text-xs font-medium text-foreground-muted hover:text-foreground" },
                    aria_pressed: locked().to_string(),
                    onclick: move |_| locked.toggle(),
                    if locked() { "Unlock layout" } else { "Lock layout" }
                }
            }

            GridLayout::Root {
                columns: 12,
                row_height: 76,
                gap: 12,
                locked: locked(),
                aria_label: "Operations metrics grid dashboard".to_string(),
                default_items: vec![
                    GridItemRect::new("latency", 1, 1, 6, 2),
                    GridItemRect::new("throughput", 7, 1, 6, 2),
                    GridItemRect::new("uptime", 1, 3, 4, 2),
                    GridItemRect::new("alerts", 5, 3, 8, 2),
                ],
                on_layout_change: move |next: Vec<GridItemRect>| layout_state.set(next),

                GridLayout::Item {
                    id: "latency".to_string(),
                    default_col: 1,
                    default_row: 1,
                    default_col_span: 6,
                    default_row_span: 2,
                    GridLayout::Handle { aria_label: "Move Latency widget".to_string(), "Latency" }
                    div { class: "mt-2 flex flex-col gap-1",
                        p { class: "font-mono text-xl font-semibold tabular-nums text-foreground",
                            "18.4 ms"
                        }
                        span { class: "text-xs text-foreground-muted", "p95 API response time" }
                    }
                    GridLayout::ResizeHandle { aria_label: "Resize Latency widget".to_string() }
                }

                GridLayout::Item {
                    id: "throughput".to_string(),
                    default_col: 7,
                    default_row: 1,
                    default_col_span: 6,
                    default_row_span: 2,
                    GridLayout::Handle { aria_label: "Move Throughput widget".to_string(), "Throughput" }
                    div { class: "mt-2 flex flex-col gap-1",
                        p { class: "font-mono text-xl font-semibold tabular-nums text-foreground",
                            "128.6k / min"
                        }
                        span { class: "text-xs text-foreground-muted", "Edge worker invocations" }
                    }
                    GridLayout::ResizeHandle { aria_label: "Resize Throughput widget".to_string() }
                }

                GridLayout::Item {
                    id: "uptime".to_string(),
                    default_col: 1,
                    default_row: 3,
                    default_col_span: 4,
                    default_row_span: 2,
                    GridLayout::Handle { aria_label: "Move Uptime widget".to_string(), "Uptime" }
                    div { class: "mt-2 flex flex-col gap-1",
                        p { class: "font-mono text-xl font-semibold tabular-nums text-foreground",
                            "99.98%"
                        }
                        span { class: "text-xs text-foreground-muted", "Rolling 30-day SLA" }
                    }
                    GridLayout::ResizeHandle { aria_label: "Resize Uptime widget".to_string() }
                }

                GridLayout::Item {
                    id: "alerts".to_string(),
                    default_col: 5,
                    default_row: 3,
                    default_col_span: 8,
                    default_row_span: 2,
                    GridLayout::Handle { aria_label: "Move Alerts widget".to_string(), "Alerts" }
                    div { class: "mt-2 flex flex-col gap-1",
                        p { class: "font-mono text-sm font-semibold text-foreground",
                            "2 active advisories"
                        }
                        span { class: "text-xs text-foreground-muted",
                            "eu-west-1 cache warming · ap-southeast-1 certificate renewal due in 14d"
                        }
                    }
                    GridLayout::ResizeHandle { aria_label: "Resize Alerts widget".to_string() }
                }
            }

            div { class: "mt-3 flex flex-wrap gap-2 border-t border-border pt-3",
                for item in layout_state() {
                    span { class: "rounded border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                        "{item.id}: c{item.col} r{item.row} ({item.col_span}×{item.row_span})"
                    }
                }
            }
        }
    }
}
