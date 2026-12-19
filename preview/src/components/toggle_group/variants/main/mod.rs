use dioxus::prelude::*;
use dioxus_components::toggle_group::{ToggleGroup, ToggleItem};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                "Text Formatting Toolbar"
            }
            ToggleGroup { horizontal: true, allow_multiple_pressed: true,
                ToggleItem { index: 0usize,
                    b { "B" }
                }
                ToggleItem { index: 1usize,
                    i { "I" }
                }
                ToggleItem { index: 2usize,
                    u { "U" }
                }
            }
        }
    }
}
