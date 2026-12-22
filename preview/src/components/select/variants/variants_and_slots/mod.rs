use dioxus::prelude::*;
use dioxus_components::select::*;

#[component]
pub fn Demo() -> Element {
    let mut role = use_signal(|| Some("architect".to_string()));

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 22rem;",
            Select::<String> {
                default_value: role(),
                on_value_change: move |v| role.set(v),
                variant: SelectVariant::Outline,
                size: SelectSize::Md,
                full_width: true,
                aria_label: Some("Workspace role".to_string()),
                placeholder: Some("Select role...".to_string()),
                helper_text: Some("Supports option descriptions, badges, and footer actions.".to_string()),
                footer: Some(rsx! {
                    SelectFooter {
                        SelectActionButton { variant: SelectActionVariant::Ghost, full_width: true, "+ Create Custom Role" }
                    }
                }),
                SelectOption::<String> { value: "owner".to_string(), index: 0usize, badge: Some("Full".to_string()), description: Some("Billing, domains, and all studios".to_string()), "Workspace Owner" }
                SelectOption::<String> { value: "architect".to_string(), index: 1usize, badge: Some("Default".to_string()), description: Some("Universal Studio & Theme Marketplace".to_string()), "Systems Architect" }
                SelectOption::<String> { value: "editor".to_string(), index: 2usize, description: Some("Content-only locked template editing".to_string()), "Content Editor" }
            }
            Select::<String> {
                variant: SelectVariant::Filled,
                size: SelectSize::Sm,
                invalid: true,
                aria_label: Some("Deployment region".to_string()),
                error_message: Some("Please choose a deployment region.".to_string()),
                placeholder: Some("Invalid select state...".to_string()),
                full_width: true,
                SelectOption::<String> { value: "sin".to_string(), index: 0usize, "Singapore (SIN)" }
                SelectOption::<String> { value: "fra".to_string(), index: 1usize, "Frankfurt (FRA)" }
            }
        }
    }
}
