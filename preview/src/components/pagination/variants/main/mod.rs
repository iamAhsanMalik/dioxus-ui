use dioxus::prelude::*;
use dioxus_components::pagination::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
    PaginationNext, PaginationPrevious,
};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-lg flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex w-full items-center justify-between text-xs text-foreground-subtle",
                span { "Showing 11–20 of 48 components" }
                span { "Page 2 of 5" }
            }
            Pagination {
                PaginationContent {
                    PaginationItem {
                        PaginationPrevious { href: "#" }
                    }
                    PaginationItem {
                        PaginationLink { href: "#", "1" }
                    }
                    PaginationItem {
                        PaginationLink { href: "#", is_active: true, "2" }
                    }
                    PaginationItem {
                        PaginationLink { href: "#", "3" }
                    }
                    PaginationItem {
                        PaginationEllipsis {}
                    }
                    PaginationItem {
                        PaginationNext { href: "#" }
                    }
                }
            }
        }
    }
}
