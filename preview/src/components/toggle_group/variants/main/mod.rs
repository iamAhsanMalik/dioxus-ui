use dioxus::prelude::*;
use dioxus_components::ToggleGroup;
use dioxus_components::toggle_group::ToggleGroup;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                "Text Formatting Toolbar"
            }
            ToggleGroup::Root { horizontal: true, allow_multiple_pressed: true,
                ToggleGroup::Item { index: 0usize,
                    b { "B" }
                }
                ToggleGroup::Item { index: 1usize,
                    i { "I" }
                }
                ToggleGroup::Item { index: 2usize,
                    u { "U" }
                }
            }
        }
    }
}
