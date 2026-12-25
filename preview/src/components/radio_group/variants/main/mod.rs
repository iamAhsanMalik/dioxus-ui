use dioxus::prelude::*;
use dioxus_components::RadioGroup;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-medium text-foreground", "Accent Color" }
                span { class: "text-xs text-foreground-subtle",
                    "Use Arrow keys to navigate options. Disabled items are skipped."
                }
            }
            RadioGroup::Root {
                RadioGroup::Item { value: "option1".to_string(), index: 0usize, "Blue" }
                RadioGroup::Item { value: "option2".to_string(), index: 1usize, "Red" }
                RadioGroup::Item { value: "option3".to_string(), index: 2usize, disabled: true, "Green" }
            }
        }
    }
}
