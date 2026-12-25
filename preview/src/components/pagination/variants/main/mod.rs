use dioxus::prelude::*;
use dioxus_components::Pagination;

#[component]
pub fn Demo() -> Element {
    let mut page = use_signal(|| 2usize);
    let current = page();

    let start = (current - 1) * 10 + 1;
    let end = (current * 10).min(48);

    let items: &[(&str, &str)] = match current {
        1 => &[
            ("Accordion", "Disclosure"),
            ("Alert", "Feedback"),
            ("Avatar", "Display"),
        ],
        3 => &[
            ("Dialog", "Overlay"),
            ("Dropdown Menu", "Navigation"),
            ("Hover Card", "Overlay"),
        ],
        _ => &[
            ("Button", "Action"),
            ("Calendar", "Date & Time"),
            ("Combobox", "Input"),
        ],
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 32rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-sm font-semibold text-foreground", "Component Directory" }
                span { class: "font-mono text-xs tabular-nums text-foreground-subtle",
                    "Showing {start}–{end} of 48 · Page {current}/5"
                }
            }

            // Compact live page slice
            div {
                class: "rounded-lg border border-border bg-surface-subtle",
                style: "display: flex; flex-direction: column;",
                for (idx, (name, cat)) in items.iter().enumerate() {
                    div {
                        key: "{name}",
                        class: if idx > 0 { "border-t border-border px-3.5 py-2" } else { "px-3.5 py-2" },
                        style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                        span { class: "text-xs font-medium text-foreground", "{name}" }
                        span { class: "font-mono text-xs text-foreground-muted", "{cat}" }
                    }
                }
            }

            // Preserves Playwright landmark "pagination", initial [aria-current="page"] == "2", Previous & Next links
            div { style: "display: flex; justify-content: center;",
                Pagination::Root {
                    Pagination::Content {
                        Pagination::Item {
                            Pagination::Previous {
                                href: "#prev",
                                onclick: move |evt: MouseEvent| {
                                    evt.prevent_default();
                                    if page() > 1 {
                                        page -= 1;
                                    }
                                },
                            }
                        }
                        for p in 1usize..=3 {
                            Pagination::Item {
                                Pagination::Link {
                                    href: "#page-{p}",
                                    is_active: current == p,
                                    onclick: move |evt: MouseEvent| {
                                        evt.prevent_default();
                                        page.set(p);
                                    },
                                    "{p}"
                                }
                            }
                        }
                        Pagination::Item { Pagination::Ellipsis {} }
                        Pagination::Item {
                            Pagination::Next {
                                href: "#next",
                                onclick: move |evt: MouseEvent| {
                                    evt.prevent_default();
                                    if page() < 3 {
                                        page += 1;
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
