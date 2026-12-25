use dioxus::prelude::*;
use dioxus_components::GridLayout;

#[component]
pub fn Demo() -> Element {
    let mut range = use_signal(|| "1H");
    let (traffic, traffic_delta, errors, error_note, p95) = match range() {
        "24H" => ("1.04M req/hr", "+8.1% vs yesterday", "0.01% 5xx", "99.99% SLA met", "18 ms"),
        "7D" => ("7.12M req/day", "+19.6% week over week", "0.03% 5xx", "2 edge failovers", "21 ms"),
        _ => ("42.8k req/min", "+12.4% vs last hour", "0.02% 5xx", "All 14 regions healthy", "14 ms"),
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 48rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Edge Telemetry Grid" }
                    span { class: "text-xs text-foreground-muted",
                        "Move or resize widgets with pointer drag or keyboard handles"
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.25rem;",
                    for opt in ["1H", "24H", "7D"] {
                        button {
                            r#type: "button",
                            class: if range() == opt { "rounded-md border border-border bg-foreground px-2.5 py-1 font-mono text-xs font-medium text-background" } else { "rounded-md border border-border bg-surface-subtle px-2.5 py-1 font-mono text-xs text-foreground-muted" },
                            style: "cursor: pointer; white-space: nowrap;",
                            onclick: move |_| range.set(opt),
                            "{opt}"
                        }
                    }
                }
            }
            GridLayout::Root { columns: 6, row_height: 84,
                GridLayout::Item {
                    id: "traffic".to_string(),
                    default_col: 1,
                    default_row: 1,
                    default_col_span: 3,
                    default_row_span: 2,
                    GridLayout::Handle { aria_label: "Move Traffic widget".to_string(), "Traffic" }
                    div {
                        class: "mt-2",
                        style: "display: flex; flex-direction: column; gap: 0.25rem;",
                        p { class: "m-0 font-mono text-xl font-semibold tabular-nums text-foreground",
                            "{traffic}"
                        }
                        span { class: "text-xs text-foreground-muted", "{traffic_delta}" }
                        span { class: "mt-1 font-mono text-[11px] text-foreground-subtle",
                            "Window: {range()}"
                        }
                    }
                    GridLayout::ResizeHandle { aria_label: "Resize Traffic widget".to_string() }
                }
                GridLayout::Item {
                    id: "errors".to_string(),
                    default_col: 4,
                    default_row: 1,
                    default_col_span: 3,
                    default_row_span: 2,
                    GridLayout::Handle { aria_label: "Move Errors widget".to_string(), "Errors" }
                    div {
                        class: "mt-2",
                        style: "display: flex; flex-direction: column; gap: 0.25rem;",
                        p { class: "m-0 font-mono text-xl font-semibold tabular-nums text-foreground",
                            "{errors}"
                        }
                        span { class: "text-xs text-foreground-muted", "{error_note}" }
                        span { class: "mt-1 font-mono text-[11px] text-foreground-subtle",
                            "P95 latency: {p95}"
                        }
                    }
                    GridLayout::ResizeHandle { aria_label: "Resize Errors widget".to_string() }
                }
            }
        }
    }
}
