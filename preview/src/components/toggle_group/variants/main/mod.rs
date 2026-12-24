use dioxus::prelude::*;
use dioxus_components::ToggleGroup;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-3",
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
