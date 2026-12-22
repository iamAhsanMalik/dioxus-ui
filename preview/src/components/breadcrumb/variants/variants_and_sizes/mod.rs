use dioxus::prelude::*;
use dioxus_components::breadcrumb::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.1rem; align-items: flex-start;",
            for (label, variant, size) in [
                ("Default (Sm)", BreadcrumbVariant::Default, BreadcrumbSize::Sm),
                ("Pill (Md)", BreadcrumbVariant::Pill, BreadcrumbSize::Md),
                ("Solid (Lg)", BreadcrumbVariant::Solid, BreadcrumbSize::Lg),
            ] {
                div { style: "display: flex; flex-direction: column; gap: 0.3rem;",
                    span { style: "font-size: 0.75rem; color: var(--secondary-color-5);", "{label}" }
                    Breadcrumb { variant, size, aria_label: format!("Breadcrumb {label}"),
                        BreadcrumbList {
                            BreadcrumbItem { BreadcrumbLink { href: "#home", "Workspace" } }
                            BreadcrumbSeparator {}
                            BreadcrumbItem { BreadcrumbEllipsis {} }
                            BreadcrumbSeparator {}
                            BreadcrumbItem { BreadcrumbLink { href: "#studio", "Studio" } }
                            BreadcrumbSeparator {}
                            BreadcrumbItem { BreadcrumbPage { "Hero Showcase" } }
                        }
                    }
                }
            }
        }
    }
}
