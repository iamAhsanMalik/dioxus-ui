use dioxus::prelude::*;
use dioxus_components::Image;
use dioxus_components::image::Image;

const SAMPLE_SVG: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='180' viewBox='0 0 320 180'%3E%3Cdefs%3E%3ClinearGradient id='g' x1='0' y1='0' x2='1' y2='1'%3E%3Cstop offset='0%25' stop-color='%232563eb'/%3E%3Cstop offset='100%25' stop-color='%230ea5e9'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='320' height='180' rx='12' fill='url(%23g)'/%3E%3Ccircle cx='255' cy='48' r='26' fill='white' fill-opacity='0.18'/%3E%3Cpath d='M24 140 L108 78 L174 122 L236 74 L296 140 Z' fill='white' fill-opacity='0.24'/%3E%3C/svg%3E";

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Media Preview" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Progressive image container with loading and fallback slots."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "SVG · 320×180"
                }
            }
            div { class: "overflow-hidden rounded-lg border border-border bg-surface-subtle p-3 flex justify-center",
                Image::Root {
                    Image::Img { src: SAMPLE_SVG, alt: "Sample graphic" }
                    Image::Loading { "Loading graphic..." }
                    Image::Fallback { "Failed to load" }
                }
            }
        }
    }
}
