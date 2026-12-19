use dioxus::prelude::*;
use dioxus_components::Pagination;
use dioxus_components::pagination::Pagination;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-lg flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex w-full items-center justify-between text-xs text-foreground-subtle",
                span { "Showing 11–20 of 48 components" }
                span { "Page 2 of 5" }
            }
            Pagination::Root {
                Pagination::Content {
                    Pagination::Item {
                        Pagination::Previous { href: "#" }
                    }
                    Pagination::Item {
                        Pagination::Link { href: "#", "1" }
                    }
                    Pagination::Item {
                        Pagination::Link { href: "#", is_active: true, "2" }
                    }
                    Pagination::Item {
                        Pagination::Link { href: "#", "3" }
                    }
                    Pagination::Item {
                        Pagination::Ellipsis {}
                    }
                    Pagination::Item {
                        Pagination::Next { href: "#" }
                    }
                }
            }
        }
    }
}
