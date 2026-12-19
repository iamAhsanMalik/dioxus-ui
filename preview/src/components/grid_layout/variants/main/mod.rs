use dioxus_components::grid_layout::{
    GridLayout, GridLayoutHandle, GridLayoutItem, GridLayoutResizeHandle,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "width: 100%; max-width: 44rem;",
            GridLayout {
                columns: 6,
                row_height: 84,
                GridLayoutItem {
                    id: "traffic".to_string(),
                    default_col: 1,
                    default_row: 1,
                    default_col_span: 3,
                    default_row_span: 2,
                    GridLayoutHandle {
                        aria_label: "Move Traffic widget".to_string(),
                        "Traffic"
                    }
                    p { "42.8k req/min" }
                    GridLayoutResizeHandle {
                        aria_label: "Resize Traffic widget".to_string(),
                    }
                }
                GridLayoutItem {
                    id: "errors".to_string(),
                    default_col: 4,
                    default_row: 1,
                    default_col_span: 3,
                    default_row_span: 2,
                    GridLayoutHandle {
                        aria_label: "Move Errors widget".to_string(),
                        "Errors"
                    }
                    p { "0.02% 5xx" }
                    GridLayoutResizeHandle {
                        aria_label: "Resize Errors widget".to_string(),
                    }
                }
            }
        }
    }
}
