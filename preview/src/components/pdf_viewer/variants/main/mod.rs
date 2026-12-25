use dioxus::prelude::*;
use dioxus_components::PdfViewer;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 44rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground",
                        "Architecture Specification Viewer"
                    }
                    span { class: "text-xs text-foreground-muted",
                        "Embedded PDF toolbar with page navigation and zoom controls"
                    }
                }
                span {
                    class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] tabular-nums text-foreground-muted",
                    style: "white-space: nowrap;",
                    "4 pages · PDF"
                }
            }
            PdfViewer::Root {
                src: asset!("/assets/wcag-reference.pdf").to_string(),
                title: "WCAG-2.2-Reference.pdf".to_string(),
                total_pages: 4usize,
                height: "360px".to_string(),
            }
        }
    }
}
