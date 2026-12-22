use dioxus::prelude::*;
use dioxus_components::radio_group::*;

#[component]
pub fn Demo() -> Element {
    let mut plan = use_signal(|| "pro".to_string());
    let mut mode = use_signal(|| "3pane".to_string());

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.25rem; width: 100%; max-width: 32rem;",
            RadioGroup {
                value: mode(),
                on_value_change: move |v| mode.set(v),
                variant: RadioGroupVariant::Segmented,
                horizontal: true,
                size: RadioGroupSize::Sm,
                RadioItem { value: "3pane".to_string(), index: 0usize, "3-Pane" }
                RadioItem { value: "focus".to_string(), index: 1usize, "Focus" }
                RadioItem { value: "preview".to_string(), index: 2usize, "Preview" }
            }
            RadioGroup {
                value: plan(),
                on_value_change: move |v| plan.set(v),
                variant: RadioGroupVariant::Card,
                RadioItem {
                    value: "free".to_string(),
                    index: 0usize,
                    badge: Some("$0/mo".to_string()),
                    description: Some("1 site + BYO Cloudflare custom domain with auto SSL.".to_string()),
                    "Creator Free"
                }
                RadioItem {
                    value: "pro".to_string(),
                    index: 1usize,
                    badge: Some("Popular".to_string()),
                    description: Some("Multi-site fleet, Rank Studio, and rotatable MCP keys.".to_string()),
                    "Pro Studio"
                }
            }
        }
    }
}
