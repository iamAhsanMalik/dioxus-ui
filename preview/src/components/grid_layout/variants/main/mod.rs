use dioxus::prelude::*;
use dioxus_components::grid_layout::{
    GridLayout, GridLayoutHandle, GridLayoutItem, GridLayoutResizeHandle,
};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-3xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Telemetry Dashboard" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Move widgets with arrow keys on the drag handle, or click the resize control."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                    "6-col grid"
                }
            }
            GridLayout { columns: 6, row_height: 84,
                GridLayoutItem {
                    id: "traffic".to_string(),
                    default_col: 1,
                    default_row: 1,
                    default_col_span: 3,
                    default_row_span: 2,
                    GridLayoutHandle { aria_label: "Move Traffic widget".to_string(), "Traffic" }
                    div { class: "mt-2 flex flex-col gap-1",
                        p { class: "font-mono text-xl font-semibold tabular-nums text-foreground",
                            "42.8k req/min"
                        }
                        span { class: "text-xs text-foreground-muted", "+12.4% vs last hour" }
                    }
                    GridLayoutResizeHandle { aria_label: "Resize Traffic widget".to_string() }
                }
                GridLayoutItem {
                    id: "errors".to_string(),
                    default_col: 4,
                    default_row: 1,
                    default_col_span: 3,
                    default_row_span: 2,
                    GridLayoutHandle { aria_label: "Move Errors widget".to_string(), "Errors" }
                    div { class: "mt-2 flex flex-col gap-1",
                        p { class: "font-mono text-xl font-semibold tabular-nums text-foreground",
                            "0.02% 5xx"
                        }
                        span { class: "text-xs text-foreground-muted", "All 14 regions healthy" }
                    }
                    GridLayoutResizeHandle { aria_label: "Resize Errors widget".to_string() }
                }
            }
        }
    }
}
