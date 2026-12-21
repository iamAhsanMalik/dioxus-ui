use dioxus::prelude::*;
use dioxus_components::carousel::*;

#[component]
pub fn Demo() -> Element {
    let slides = [
        ("Zero-JS Edge", "Compile semantic HTML + CSS with 0 KB framework JS."),
        ("Declarative Themes", "Swap complete site skins without touching content."),
        ("Blitz Native Ready", "100% Rust primitives for WebAssembly and Desktop."),
    ];

    rsx! {
        div { style: "width: 100%; max-width: 30rem;",
            Carousel { count: slides.len(), variant: CarouselVariant::Cards, loop_slides: true,
                CarouselViewport {
                    CarouselTrack {
                        for (idx, (title, body)) in slides.iter().enumerate() {
                            CarouselSlide { index: idx,
                                div { style: "padding: 1.5rem; border: 1px solid var(--primary-color-6); border-radius: 0.5rem; background: var(--primary-color-1);",
                                    strong { "{title}" }
                                    p { style: "margin: 0.4rem 0 0; font-size: 0.85rem; color: var(--secondary-color-5);", "{body}" }
                                }
                            }
                        }
                    }
                }
                div { style: "display: flex; align-items: center; justify-content: space-between; margin-top: 0.75rem;",
                    CarouselPrevious {}
                    CarouselIndicators { style: CarouselIndicatorStyle::Pills,
                        for idx in 0..slides.len() {
                            CarouselIndicator { index: idx }
                        }
                    }
                    CarouselNext {}
                }
            }
        }
    }
}
