use dioxus::prelude::*;
use dioxus_components::PdfViewer;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-2xl",
            PdfViewer::Root {
                src: asset!("/assets/wcag-reference.pdf").to_string(),
                title: "WCAG-2.2-Reference.pdf".to_string(),
                total_pages: 4usize,
                height: "360px".to_string(),
            }
        }
    }
}
