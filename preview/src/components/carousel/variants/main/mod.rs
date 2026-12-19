use dioxus_components::carousel::{
    Carousel, CarouselIndicator, CarouselIndicators, CarouselNext, CarouselPrevious,
    CarouselSlide, CarouselTrack, CarouselViewport,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut index = use_signal(|| 0usize);

    rsx! {
        div { style: "width: 100%; max-width: 24rem;",
            Carousel {
                count: 3usize,
                index: index(),
                on_index_change: move |next| index.set(next),
                loop_slides: true,
                CarouselViewport {
                    CarouselTrack {
                        CarouselSlide { index: 0,
                            div { style: "padding: 2rem; text-align: center;", "Slide 1: Overview" }
                        }
                        CarouselSlide { index: 1,
                            div { style: "padding: 2rem; text-align: center;", "Slide 2: Performance" }
                        }
                        CarouselSlide { index: 2,
                            div { style: "padding: 2rem; text-align: center;", "Slide 3: Accessibility" }
                        }
                    }
                }
                div { style: "display: flex; align-items: center; justify-content: space-between; margin-top: 0.75rem;",
                    CarouselPrevious {}
                    CarouselIndicators {
                        CarouselIndicator { index: 0 }
                        CarouselIndicator { index: 1 }
                        CarouselIndicator { index: 2 }
                    }
                    CarouselNext {}
                }
            }
            p { "data-carousel-demo-index": "{index()}", "Active slide: {index() + 1}" }
        }
    }
}
