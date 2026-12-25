use dioxus::prelude::*;
use dioxus_components::PdfViewer;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-2.5",
            span { class: "text-sm font-medium text-foreground",
                "Architecture Specification Viewer"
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
