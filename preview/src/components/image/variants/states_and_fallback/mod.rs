use dioxus::prelude::*;
use dioxus_components::image::{Image, ImageFallback, ImageImg, ImageLoading, ImageStatus};

const VALID_PRIMARY_SVG: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='180' viewBox='0 0 320 180'%3E%3Cdefs%3E%3ClinearGradient id='g1' x1='0' y1='0' x2='1' y2='1'%3E%3Cstop offset='0%25' stop-color='%232563eb'/%3E%3Cstop offset='100%25' stop-color='%230ea5e9'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='320' height='180' rx='10' fill='url(%23g1)'/%3E%3Ccircle cx='255' cy='48' r='24' fill='white' fill-opacity='0.2'/%3E%3Cpath d='M24 146 L108 78 L174 122 L236 74 L296 146 Z' fill='white' fill-opacity='0.26'/%3E%3C/svg%3E";
const VALID_ALT_SVG: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='180' viewBox='0 0 320 180'%3E%3Cdefs%3E%3ClinearGradient id='g2' x1='0' y1='1' x2='1' y2='0'%3E%3Cstop offset='0%25' stop-color='%2310b981'/%3E%3Cstop offset='100%25' stop-color='%2306b6d4'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='320' height='180' rx='10' fill='url(%23g2)'/%3E%3Crect x='36' y='44' width='110' height='92' rx='8' fill='white' fill-opacity='0.2'/%3E%3Ccircle cx='226' cy='90' r='44' fill='white' fill-opacity='0.22'/%3E%3C/svg%3E";
const BROKEN_IMG_URL: &str = "https://invalid-host.example/missing-image.png";
const PENDING_IMG_URL: &str = "https://httpbin.org/delay/3600";

fn status_badge_style(status: ImageStatus) -> &'static str {
    match status {
        ImageStatus::Loading => {
            "color: #b45309; border: 1px solid #f59e0b; background: rgba(245, 158, 11, 0.12);"
        }
        ImageStatus::Loaded => {
            "color: #047857; border: 1px solid #10b981; background: rgba(16, 185, 129, 0.12);"
        }
        ImageStatus::Error => {
            "color: #b91c1c; border: 1px solid #ef4444; background: rgba(239, 68, 68, 0.12);"
        }
    }
}

#[component]
pub fn Demo() -> Element {
    let mut active_src = use_signal(|| VALID_PRIMARY_SVG.to_string());
    let mut active_lazy = use_signal(|| false);
    let mut interactive_status = use_signal(|| ImageStatus::Loading);
    let mut loaded_status = use_signal(|| ImageStatus::Loading);
    let mut error_status = use_signal(|| ImageStatus::Loading);
    let mut event_count = use_signal(|| 0usize);

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-5 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "States, Lazy Loading & Fallback" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Live ImageStatus tracking via on_status_change, lazy attribute, loading indicator, and error fallback."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-xs text-foreground-muted",
                    "{event_count()} status events"
                }
            }

            div {
                style: "display: flex; flex-direction: column; gap: 0.75rem;",
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                    div { style: "display: flex; flex-wrap: wrap; gap: 0.375rem;",
                        for (label, url) in [
                            ("Ocean SVG", VALID_PRIMARY_SVG),
                            ("Emerald SVG", VALID_ALT_SVG),
                            ("Broken URL", BROKEN_IMG_URL),
                            ("Slow Loading", PENDING_IMG_URL),
                        ] {
                            button {
                                r#type: "button",
                                style: if active_src() == url {
                                    "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--dx-accent); background: var(--dx-accent); color: #fff; font-size: 0.75rem; font-weight: 600; cursor: pointer;"
                                } else {
                                    "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-1); color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;"
                                },
                                onclick: move |_| {
                                    active_src.set(url.to_string());
                                    interactive_status.set(ImageStatus::Loading);
                                },
                                "{label}"
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        style: "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: transparent; color: var(--secondary-color-4); font-size: 0.75rem; font-family: monospace; cursor: pointer;",
                        onclick: move |_| active_lazy.toggle(),
                        if active_lazy() { "lazy: true" } else { "lazy: false" }
                    }
                }
                div {
                    style: "display: flex; align-items: center; justify-content: center; min-height: 11.5rem; border-radius: 0.5rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-1); padding: 0.75rem; overflow: hidden;",
                    Image {
                        on_status_change: move |status: ImageStatus| {
                            interactive_status.set(status);
                            event_count += 1;
                        },
                        ImageImg {
                            src: active_src(),
                            alt: "Interactive image preview",
                            lazy: active_lazy(),
                            style: "max-width: 100%; border-radius: 0.5rem;",
                        }
                        ImageLoading {
                            div { style: "padding: 2rem 1rem; font-size: 0.75rem; color: var(--secondary-color-4); opacity: 0.75;",
                                "Loading media asset..."
                            }
                        }
                        ImageFallback {
                            div { style: "padding: 2rem 1rem; font-size: 0.75rem; text-align: center; color: #b91c1c;",
                                div { style: "font-weight: 600;", "Image unavailable" }
                                div { style: "margin-top: 0.25rem; font-size: 0.7rem; opacity: 0.8;",
                                    "Rendered via ImageFallback slot."
                                }
                            }
                        }
                    }
                }
                div { style: "display: flex; align-items: center; justify-content: space-between; font-size: 0.75rem;",
                    span { class: "text-foreground-muted", "Interactive ImageStatus" }
                    span {
                        style: "padding: 0.125rem 0.5rem; border-radius: 9999px; font-family: monospace; font-size: 0.7rem; font-weight: 600; {status_badge_style(interactive_status())}",
                        "{interactive_status():?}"
                    }
                }
            }

            div {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
                div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-3",
                    div { style: "display: flex; align-items: center; justify-content: space-between; font-size: 0.75rem;",
                        span { class: "font-semibold text-foreground", "Lazy Loaded" }
                        span { style: "font-family: monospace; font-size: 0.65rem;", "{loaded_status():?}" }
                    }
                    Image {
                        on_status_change: move |status: ImageStatus| loaded_status.set(status),
                        ImageImg {
                            src: VALID_ALT_SVG,
                            alt: "Lazy loaded graphic",
                            lazy: true,
                            style: "width: 100%; border-radius: 0.375rem;",
                        }
                        ImageLoading { "Loading..." }
                        ImageFallback { "Failed to load" }
                    }
                }
                div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-3",
                    div { style: "display: flex; align-items: center; justify-content: space-between; font-size: 0.75rem;",
                        span { class: "font-semibold text-foreground", "Fallback State" }
                        span { style: "font-family: monospace; font-size: 0.65rem;", "{error_status():?}" }
                    }
                    Image {
                        on_status_change: move |status: ImageStatus| error_status.set(status),
                        ImageImg {
                            src: BROKEN_IMG_URL,
                            alt: "Broken image example",
                            lazy: false,
                        }
                        ImageLoading { "Loading..." }
                        ImageFallback {
                            div {
                                style: "padding: 2.25rem 1rem; border-radius: 0.375rem; border: 1px dashed var(--primary-color-6); text-align: center; font-size: 0.75rem;",
                                "Fallback triggered (Error)"
                            }
                        }
                    }
                }
            }
        }
    }
}
