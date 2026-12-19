use dioxus_components::image::{Image, ImageFallback, ImageImg, ImageLoading};
use dioxus::prelude::*;

const SAMPLE_SVG: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='90'%3E%3Crect width='160' height='90' fill='%232563eb'/%3E%3C/svg%3E";

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; gap: 1rem; align-items: center;",
            Image {
                ImageImg { src: SAMPLE_SVG, alt: "Sample graphic" }
                ImageLoading { "Loading graphic..." }
                ImageFallback { "Failed to load" }
            }
        }
    }
}
