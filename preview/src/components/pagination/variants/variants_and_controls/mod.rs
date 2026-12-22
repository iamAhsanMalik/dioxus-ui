use dioxus::prelude::*;
use dioxus_components::pagination::*;

#[component]
pub fn Demo() -> Element {
    let mut page = use_signal(|| 3usize);
    let mut page_size = use_signal(|| 25usize);
    let total_pages = 12usize;

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.15rem; align-items: center; width: 100%;",
            Pagination { variant: PaginationVariant::Pill, size: PaginationSize::Md,
                PaginationContent {
                    PaginationItem {
                        PaginationFirst { disabled: page() <= 1, onclick: move |_| page.set(1) }
                    }
                    PaginationItem {
                        PaginationPrevious { disabled: page() <= 1, onclick: move |_| page.set(page().saturating_sub(1).max(1)) }
                    }
                    for token in compute_page_range(page(), total_pages, 1, 1) {
                        match token {
                            PaginationToken::Page(p) => rsx! {
                                PaginationItem {
                                    PaginationLink {
                                        is_active: p == page(),
                                        onclick: move |_| page.set(p),
                                        "{p}"
                                    }
                                }
                            },
                            PaginationToken::Ellipsis => rsx! {
                                PaginationItem { PaginationEllipsis {} }
                            },
                        }
                    }
                    PaginationItem {
                        PaginationNext { disabled: page() >= total_pages, onclick: move |_| page.set((page() + 1).min(total_pages)) }
                    }
                    PaginationItem {
                        PaginationLast { disabled: page() >= total_pages, onclick: move |_| page.set(total_pages) }
                    }
                }
            }
            div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 1rem;",
                PaginationSummary { current_page: page(), total_pages, total_items: Some(total_pages * page_size()), page_size: Some(page_size()) }
                PaginationPageSize { value: page_size(), on_change: move |v| page_size.set(v) }
                PaginationJumpTo { total_pages, on_jump: move |p| page.set(p) }
            }
        }
    }
}
