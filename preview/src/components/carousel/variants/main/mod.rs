use dioxus::prelude::*;
use dioxus_components::carousel::{
    Carousel, CarouselIndicator, CarouselIndicators, CarouselNext, CarouselPrevious, CarouselSlide,
    CarouselTrack, CarouselViewport,
};

#[component]
pub fn Demo() -> Element {
    let mut index = use_signal(|| 0usize);

    rsx! {
        div { class: "w-full max-w-lg rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Feature Highlights" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Looping slide carousel with accessible tab indicators."
                    }
                }
                p {
                    class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] font-medium text-foreground-muted",
                    "data-carousel-demo-index": "{index()}",
                    "Active slide: {index() + 1}"
                }
            }
            Carousel {
                count: 3usize,
                index: index(),
                on_index_change: move |next| index.set(next),
                loop_slides: true,
                CarouselViewport {
                    CarouselTrack {
                        CarouselSlide { index: 0,
                            div { class: "flex flex-col items-center justify-center gap-2 rounded-lg border border-border bg-surface-subtle px-6 py-10 text-center",
                                span { class: "rounded-full border border-border bg-surface px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                                    "01 / 03"
                                }
                                h4 { class: "text-base font-semibold text-foreground",
                                    "Slide 1: Overview"
                                }
                                p { class: "max-w-xs text-xs text-foreground-muted",
                                    "80+ composable Rust UI primitives built for web, desktop, and mobile."
                                }
                            }
                        }
                        CarouselSlide { index: 1,
                            div { class: "flex flex-col items-center justify-center gap-2 rounded-lg border border-border bg-surface-subtle px-6 py-10 text-center",
                                span { class: "rounded-full border border-border bg-surface px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                                    "02 / 03"
                                }
                                h4 { class: "text-base font-semibold text-foreground",
                                    "Slide 2: Performance"
                                }
                                p { class: "max-w-xs text-xs text-foreground-muted",
                                    "Fine-grained reactive signals with zero unnecessary subtree re-renders."
                                }
                            }
                        }
                        CarouselSlide { index: 2,
                            div { class: "flex flex-col items-center justify-center gap-2 rounded-lg border border-border bg-surface-subtle px-6 py-10 text-center",
                                span { class: "rounded-full border border-border bg-surface px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                                    "03 / 03"
                                }
                                h4 { class: "text-base font-semibold text-foreground",
                                    "Slide 3: Accessibility"
                                }
                                p { class: "max-w-xs text-xs text-foreground-muted",
                                    "WAI-ARIA roles, roving focus, and keyboard controls out of the box."
                                }
                            }
                        }
                    }
                }
                div { class: "mt-4 flex items-center justify-between",
                    CarouselPrevious {}
                    CarouselIndicators {
                        CarouselIndicator { index: 0 }
                        CarouselIndicator { index: 1 }
                        CarouselIndicator { index: 2 }
                    }
                    CarouselNext {}
                }
            }
        }
    }
}
