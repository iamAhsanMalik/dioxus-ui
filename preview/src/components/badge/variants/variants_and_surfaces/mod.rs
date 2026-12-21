use dioxus::prelude::*;
use dioxus_components::badge::*;

#[component]
pub fn Demo() -> Element {
    let variants = [
        ("Primary", BadgeVariant::Primary),
        ("Secondary", BadgeVariant::Secondary),
        ("Success", BadgeVariant::Success),
        ("Warning", BadgeVariant::Warning),
        ("Destructive", BadgeVariant::Destructive),
        ("Info", BadgeVariant::Info),
    ];

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%;",
            for (surface_name, surface) in [("Solid", BadgeStyle::Solid), ("Soft", BadgeStyle::Soft), ("Outline", BadgeStyle::Outline)] {
                div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;",
                    span { style: "width: 4.5rem; font-size: 0.78rem; color: var(--secondary-color-5);", "{surface_name}" }
                    for (label, variant) in variants {
                        Badge { variant, surface, "{label}" }
                    }
                }
            }
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;",
                span { style: "width: 4.5rem; font-size: 0.78rem; color: var(--secondary-color-5);", "Sizes" }
                Badge { variant: BadgeVariant::Info, surface: BadgeStyle::Soft, size: BadgeSize::Sm, "Small" }
                Badge { variant: BadgeVariant::Info, surface: BadgeStyle::Soft, size: BadgeSize::Md, "Medium" }
                Badge { variant: BadgeVariant::Info, surface: BadgeStyle::Soft, size: BadgeSize::Lg, "Large" }
            }
        }
    }
}
