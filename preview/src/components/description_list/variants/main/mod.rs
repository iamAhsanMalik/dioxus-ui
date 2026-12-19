use dioxus::prelude::*;
use dioxus_components::DescriptionList;
use dioxus_components::description_list::DescriptionList;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Package Specification" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Structured key-value metadata for release manifests and summaries."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] font-medium text-foreground-muted",
                    "v0.8.2"
                }
            }
            DescriptionList::Root { columns: 2, bordered: true,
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
