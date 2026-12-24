use dioxus::prelude::*;
use dioxus_components::pdf_viewer::{sanitize_pdf_url, PdfViewer};

const BTN_STYLE: &str = "padding: 0.3rem 0.65rem; border-radius: 0.375rem; border: 1px solid #cbd5e1; background: #ffffff; color: #0f172a; font-size: 0.75rem; font-weight: 500; cursor: pointer;";
const BTN_ACTIVE_STYLE: &str = "padding: 0.3rem 0.65rem; border-radius: 0.375rem; border: 1px solid #0f172a; background: #0f172a; color: #ffffff; font-size: 0.75rem; font-weight: 600; cursor: pointer;";

#[component]
pub fn Demo() -> Element {
    let mut default_page = use_signal(|| 2usize);
    let mut default_zoom = use_signal(|| 1.25f32);
    let mut default_sidebar_open = use_signal(|| true);
    let mut height = use_signal(|| "400px".to_string());
    let mut mount_key = use_signal(|| 0usize);

    let safe_src = asset!("/assets/wcag-reference.pdf").to_string();
    let safe_check = sanitize_pdf_url(&safe_src).is_some();
    let blocked_check = sanitize_pdf_url("javascript:alert(1)").is_none();

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 48rem;",
            div { style: "display: flex; flex-direction: column; gap: 0.75rem; padding: 1rem; border-radius: 0.75rem; border: 1px solid #e2e8f0; background: #f8fafc;",
                div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                    div {
                        h3 { style: "margin: 0; font-size: 0.9rem; font-weight: 600; color: #0f172a;",
                            "PDF Viewer — Sidebar & Initial State Controls"
                        }
                        p { style: "margin: 0.15rem 0 0; font-size: 0.75rem; color: #64748b;",
                            "Configure Wave 1 defaults (default_page, default_zoom, default_sidebar_open) and remount."
                        }
                    }
                    span { style: "font-size: 0.7rem; font-family: ui-monospace, monospace; padding: 0.2rem 0.5rem; border-radius: 9999px; border: 1px solid #cbd5e1; background: #ffffff; color: #334155;",
                        "sanitize_pdf_url: ok={safe_check}, xss_blocked={blocked_check}"
                    }
                }

                div { style: "display: flex; flex-wrap: wrap; gap: 1rem; align-items: center;",
                    div { style: "display: flex; align-items: center; gap: 0.35rem;",
                        span { style: "font-size: 0.72rem; font-weight: 600; color: #475569;", "Start Page:" }
                        for p in [1usize, 2, 3, 4] {
                            button {
                                r#type: "button",
                                style: if default_page() == p { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                onclick: move |_| {
                                    default_page.set(p);
                                    mount_key.set(mount_key() + 1);
                                },
                                "P{p}"
                            }
                        }
                    }

                    div { style: "display: flex; align-items: center; gap: 0.35rem;",
                        span { style: "font-size: 0.72rem; font-weight: 600; color: #475569;", "Initial Zoom:" }
                        for (lbl, z) in [("75%", 0.75f32), ("100%", 1.0), ("125%", 1.25), ("150%", 1.5)] {
                            button {
                                r#type: "button",
                                style: if (default_zoom() - z).abs() < 0.01 { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                onclick: move |_| {
                                    default_zoom.set(z);
                                    mount_key.set(mount_key() + 1);
                                },
                                "{lbl}"
                            }
                        }
                    }

                    button {
                        r#type: "button",
                        style: if default_sidebar_open() { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                        onclick: move |_| {
                            default_sidebar_open.toggle();
                            mount_key.set(mount_key() + 1);
                        },
                        if default_sidebar_open() { "Sidebar: Open" } else { "Sidebar: Closed" }
                    }

                    div { style: "display: flex; align-items: center; gap: 0.35rem;",
                        span { style: "font-size: 0.72rem; font-weight: 600; color: #475569;", "Height:" }
                        for h in ["320px", "400px", "500px"] {
                            button {
                                r#type: "button",
                                style: if height() == h { BTN_ACTIVE_STYLE } else { BTN_STYLE },
                                onclick: move |_| {
                                    height.set(h.to_string());
                                    mount_key.set(mount_key() + 1);
                                },
                                "{h}"
                            }
                        }
                    }
                }
            }

            PdfViewer {
                key: "pdf-{mount_key()}",
                src: safe_src,
                title: "WCAG-2.2-Reference.pdf".to_string(),
                total_pages: 4,
                default_page: default_page(),
                default_zoom: default_zoom(),
                default_sidebar_open: default_sidebar_open(),
                height: height(),
                aria_label: "Interactive WCAG 2.2 PDF specification viewer".to_string(),
            }
        }
    }
}
