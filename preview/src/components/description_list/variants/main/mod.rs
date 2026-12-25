use dioxus::prelude::*;
use dioxus_components::DescriptionList;

#[component]
pub fn Demo() -> Element {
    let mut columns = use_signal(|| 2usize);
    let mut bordered = use_signal(|| true);

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 34rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Package Metadata" }
                    span { class: "text-xs text-foreground-subtle",
                        "Structured semantic <dl>/<dt>/<dd> grid."
                    }
                }
                div { style: "display: inline-flex; gap: 0.25rem;",
                    button {
                        r#type: "button",
                        style: pill_style(columns() == 1),
                        onclick: move |_| columns.set(1),
                        "1 Col"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(columns() == 2),
                        onclick: move |_| columns.set(2),
                        "2 Cols"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(bordered()),
                        onclick: move |_| bordered.toggle(),
                        "Bordered"
                    }
                }
            }

            // Preserves Playwright description_list.spec.ts: [data-dl-root], 4 dt, first dd == "Dioxus 0.8"
            DescriptionList::Root { columns: columns(), bordered: bordered(),
                DescriptionList::Item {
                    DescriptionList::Term { "Framework" }
                    DescriptionList::Details { "Dioxus 0.8" }
                }
                DescriptionList::Item {
                    DescriptionList::Term { "Architecture" }
                    DescriptionList::Details { "Headless Primitives" }
                }
                DescriptionList::Item {
                    DescriptionList::Term { "License" }
                    DescriptionList::Details { "MIT / Apache-2.0" }
                }
                DescriptionList::Item {
                    DescriptionList::Term { "Status" }
                    DescriptionList::Details { "Production Ready" }
                }
            }
        }
    }
}
