use dioxus::prelude::*;
use dioxus_components::GridLayout;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-3xl",
            GridLayout::Root { columns: 6, row_height: 84,
                GridLayout::Item {
                    id: "traffic".to_string(),
                    default_col: 1,
                    default_row: 1,
                    default_col_span: 3,
                    default_row_span: 2,
                    GridLayout::Handle { aria_label: "Move Traffic widget".to_string(), "Traffic" }
                    div { class: "mt-2 flex flex-col gap-1",
                        p { class: "m-0 font-mono text-xl font-semibold tabular-nums text-foreground",
                            "42.8k req/min"
                        }
                        span { class: "text-xs text-foreground-muted", "+12.4% vs last hour" }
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
                    div { class: "mt-2 flex flex-col gap-1",
                        p { class: "m-0 font-mono text-xl font-semibold tabular-nums text-foreground",
                            "0.02% 5xx"
                        }
                        span { class: "text-xs text-foreground-muted", "All 14 regions healthy" }
                    }
                    GridLayout::ResizeHandle { aria_label: "Resize Errors widget".to_string() }
                }
            }
        }
    }
}
