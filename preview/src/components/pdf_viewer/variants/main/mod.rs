use dioxus::prelude::*;
use dioxus_components::PdfViewer;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-semibold text-foreground", "Architecture Specification Viewer" }
                span { class: "text-xs text-foreground-subtle",
                    "Navigate pages, jump directly to a page number, rotate, zoom, print, or download."
                }
            }
            PdfViewer::Root {
                src: "https://www.w3.org/WAI/ER/tests/xhtml/testfiles/resources/pdf/dummy.pdf".to_string(),
                title: "WCAG-2.2-Reference.pdf".to_string(),
                total_pages: 4usize,
                height: "360px".to_string(),
            }
        }
    }
}
