use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronLeft, ChevronRight, PanelLeft, RotateCw, ZoomIn, ZoomOut};
use dioxus_primitives::{
    dioxus_attributes::attributes,
    merge_attributes, PdfViewer as PdfViewerPrimitive,
    Sound::{play_sound, SoundEvent},
};

pub use dioxus_primitives::PdfViewer::{
    print_document, sanitize_pdf_url, use_pdf_viewer, NextPageTrigger, PdfFitMode, PdfViewMode,
    PdfViewerContext, PrevPageTrigger, Root as PdfViewerRoot, RotateTrigger, SidebarToggle,
    TriggerProps, Viewport, ViewportProps, ZoomInTrigger, ZoomOutTrigger,
};

#[css_module("/src/components/pdf_viewer/style.css")]
pub struct Styles;

fn trigger_print() {
    print_document();
}

/// Styled responsive PDF Viewer with page navigation, zoom, rotation, print/download, and thumbnail sidebar.
#[component]
pub fn PdfViewer(
    src: String,
    #[props(default = "Document.pdf".to_string())] title: String,
    #[props(default = 1)] total_pages: usize,
    #[props(default = 1)] default_page: usize,
    #[props(default = 1.0)] default_zoom: f32,
    #[props(default = false)] default_sidebar_open: bool,
    #[props(default = "PDF document viewer".to_string())] aria_label: String,
    #[props(default = "520px".to_string())] height: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(div {
        class: Styles::dx_pdf_viewer,
    });
    let merged = merge_attributes(vec![base, attributes]);

    rsx! {
        PdfViewerPrimitive::Root {
            src,
            total_pages,
            default_page,
            default_zoom,
            default_sidebar_open,
            aria_label,
            attributes: merged,
            PdfViewerToolbar { title: title.clone() }
            div { class: Styles::dx_pdf_body, style: "height: {height};",
                PdfViewerSidebar {}
                PdfViewerPrimitive::Viewport {
                    class: Styles::dx_pdf_frame,
                    title,
                }
            }
        }
    }
}

#[component]
fn PdfViewerToolbar(title: String) -> Element {
    let mut ctx = use_pdf_viewer();
    let page = (ctx.page)();
    let total = (ctx.total_pages)();
    let zoom = ctx.zoom_percent();
    let safe_download_url = sanitize_pdf_url(&(ctx.src)());

    rsx! {
        div { class: Styles::dx_pdf_toolbar, "data-slot": "pdf-toolbar",
            div { class: Styles::dx_pdf_group,
                PdfViewerPrimitive::SidebarToggle {
                    class: Styles::dx_pdf_btn,
                    onpointerdown: move |_| play_sound(SoundEvent::Tick),
                    PanelLeft { size: 15 }
                }
                span { class: Styles::dx_pdf_title, "{title}" }
            }
            div { class: Styles::dx_pdf_group,
                PdfViewerPrimitive::PrevPageTrigger {
                    class: Styles::dx_pdf_btn,
                    onpointerdown: move |_| play_sound(SoundEvent::Tick),
                    ChevronLeft { size: 15 }
                }
                input {
                    r#type: "number",
                    class: Styles::dx_pdf_page_input,
                    min: if total == 0 { "0" } else { "1" },
                    max: "{total}",
                    value: "{page}",
                    disabled: total == 0,
                    aria_label: "Jump to page",
                    "data-slot": "pdf-page-jump",
                    onchange: move |evt| {
                        if let Ok(target) = evt.value().trim().parse::<usize>() {
                            play_sound(SoundEvent::Tick);
                            ctx.go_to_page(target);
                        }
                    },
                }
                span { class: Styles::dx_pdf_meta, "/ {total}" }
                PdfViewerPrimitive::NextPageTrigger {
                    class: Styles::dx_pdf_btn,
                    onpointerdown: move |_| play_sound(SoundEvent::Tick),
                    ChevronRight { size: 15 }
                }
            }
            div { class: Styles::dx_pdf_group,
                PdfViewerPrimitive::ZoomOutTrigger {
                    class: Styles::dx_pdf_btn,
                    onpointerdown: move |_| play_sound(SoundEvent::Detent),
                    ZoomOut { size: 15 }
                }
                span { class: Styles::dx_pdf_meta, "{zoom}%" }
                PdfViewerPrimitive::ZoomInTrigger {
                    class: Styles::dx_pdf_btn,
                    onpointerdown: move |_| play_sound(SoundEvent::Detent),
                    ZoomIn { size: 15 }
                }
                PdfViewerPrimitive::RotateTrigger {
                    class: Styles::dx_pdf_btn,
                    onpointerdown: move |_| play_sound(SoundEvent::Tick),
                    RotateCw { size: 15 }
                }
                button {
                    r#type: "button",
                    class: Styles::dx_pdf_btn,
                    aria_label: "Print PDF",
                    "data-slot": "pdf-print",
                    onclick: move |_| {
                        play_sound(SoundEvent::Tick);
                        trigger_print();
                    },
                    "Print"
                }
                if let Some(download_href) = safe_download_url {
                    a {
                        class: Styles::dx_pdf_btn,
                        href: "{download_href}",
                        download: "{title}",
                        aria_label: "Download PDF",
                        "data-slot": "pdf-download",
                        "Save"
                    }
                }
            }
        }
    }
}

#[component]
fn PdfViewerSidebar() -> Element {
    let mut ctx = use_pdf_viewer();
    if !(ctx.sidebar_open)() {
        return rsx! {};
    }
    let active = (ctx.page)();
    let total = (ctx.total_pages)().min(50);
    if total == 0 {
        return rsx! {};
    }

    rsx! {
        aside { class: Styles::dx_pdf_sidebar, aria_label: "Pages",
            for p in 1..=total {
                button {
                    r#type: "button",
                    class: Styles::dx_pdf_thumb,
                    "data-active": if p == active { "true" } else { "false" },
                    onclick: move |_| {
                        play_sound(SoundEvent::Tick);
                        ctx.go_to_page(p);
                    },
                    "Page {p}"
                }
            }
        }
    }
}
