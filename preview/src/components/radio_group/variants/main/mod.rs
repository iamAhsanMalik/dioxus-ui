use dioxus::prelude::*;
use dioxus_components::RadioGroup;
use dioxus_components::radio_group::RadioGroup;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-semibold text-foreground", "Accent Color" }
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
