use dioxus::prelude::*;
use dioxus_components::breadcrumb::{
    Breadcrumb, BreadcrumbEllipsis, BreadcrumbItem, BreadcrumbLink, BreadcrumbList,
    BreadcrumbPage, BreadcrumbSeparator,
};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-lg flex-col gap-2 rounded-xl border border-border bg-surface-subtle p-5",
            span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                "Current Location"
            }
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem { BreadcrumbLink { href: "#home", "Home" } }
                    BreadcrumbSeparator {}
                    BreadcrumbItem { BreadcrumbEllipsis {} }
                    BreadcrumbSeparator {}
                    BreadcrumbItem { BreadcrumbLink { href: "#components", "Components" } }
                    BreadcrumbSeparator {}
                    BreadcrumbItem { BreadcrumbPage { "Breadcrumb" } }
                }
            }
        }
    }
}
