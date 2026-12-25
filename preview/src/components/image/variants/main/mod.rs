use dioxus::prelude::*;
use dioxus_components::Image;

const SAMPLE_SVG: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='180' viewBox='0 0 320 180'%3E%3Cdefs%3E%3ClinearGradient id='g' x1='0' y1='0' x2='1' y2='1'%3E%3Cstop offset='0%25' stop-color='%232563eb'/%3E%3Cstop offset='100%25' stop-color='%230ea5e9'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='320' height='180' rx='12' fill='url(%23g)'/%3E%3Ccircle cx='255' cy='48' r='26' fill='white' fill-opacity='0.18'/%3E%3Cpath d='M24 140 L108 78 L174 122 L236 74 L296 140 Z' fill='white' fill-opacity='0.24'/%3E%3C/svg%3E";

#[component]
pub fn Demo() -> Element {
    let mut simulate_error = use_signal(|| false);
    let src = if simulate_error() {
        "https://invalid.example.invalid/missing-asset.png"
    } else {
        SAMPLE_SVG
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Media Asset Preview" }
                    span { class: "text-xs text-foreground-muted",
                        "Tracks loading, loaded, and fallback states automatically"
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.25rem;",
                    button {
                        r#type: "button",
                        class: if !simulate_error() { "rounded-md border border-border bg-foreground px-2 py-1 text-xs font-medium text-background" } else { "rounded-md border border-border bg-surface-subtle px-2 py-1 text-xs text-foreground-muted" },
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| simulate_error.set(false),
                        "Valid"
                    }
                    button {
                        r#type: "button",
                        class: if simulate_error() { "rounded-md border border-border bg-foreground px-2 py-1 text-xs font-medium text-background" } else { "rounded-md border border-border bg-surface-subtle px-2 py-1 text-xs text-foreground-muted" },
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| simulate_error.set(true),
                        "Fallback"
                    }
                }
            }
            div {
                class: "overflow-hidden rounded-lg border border-border bg-surface-subtle p-3",
                style: "display: flex; justify-content: center; align-items: center; min-height: 12.5rem;",
                Image::Root { key: "{simulate_error()}",
                    Image::Img { src, alt: "Sample graphic" }
                    Image::Loading { "Loading graphic..." }
                    Image::Fallback { "Failed to load" }
                }
            }
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "font-mono text-[11px] text-foreground-subtle", "320 × 180 · 16:9" }
                span { class: "font-mono text-[11px] text-foreground-muted",
                    if simulate_error() {
                        "Testing error fallback"
                    } else {
                        "SVG Data URI"
                    }
                }
            }
        }
    }
}
