use dioxus::prelude::*;
use dioxus_components::Carousel;

#[component]
pub fn Demo() -> Element {
    let mut index = use_signal(|| 0usize);

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3",
            Carousel::Root {
                count: 3usize,
                index: index(),
                on_index_change: move |next| index.set(next),
                loop_slides: true,
                Carousel::Viewport {
                    Carousel::Track {
                        Carousel::Slide { index: 0,
                            div { class: "flex h-44 flex-col items-center justify-center gap-2 rounded-lg border border-border bg-surface-subtle px-6 text-center",
                                span { class: "font-mono text-xs font-medium text-foreground-subtle",
                                    "01 / 03"
                                }
                                h4 { class: "m-0 text-base font-semibold text-foreground",
                                    "Slide 1: Overview"
                                }
                                p { class: "m-0 max-w-xs text-xs text-foreground-muted",
                                    "89 composable Rust UI primitives built for web, desktop, and mobile."
                                }
                            }
                        }
                        Carousel::Slide { index: 1,
                            div { class: "flex h-44 flex-col items-center justify-center gap-2 rounded-lg border border-border bg-surface-subtle px-6 text-center",
                                span { class: "font-mono text-xs font-medium text-foreground-subtle",
                                    "02 / 03"
                                }
                                h4 { class: "m-0 text-base font-semibold text-foreground",
                                    "Slide 2: Performance"
                                }
                                p { class: "m-0 max-w-xs text-xs text-foreground-muted",
                                    "Fine-grained reactive signals with zero unnecessary subtree re-renders."
                                }
                            }
                        }
                        Carousel::Slide { index: 2,
                            div { class: "flex h-44 flex-col items-center justify-center gap-2 rounded-lg border border-border bg-surface-subtle px-6 text-center",
                                span { class: "font-mono text-xs font-medium text-foreground-subtle",
                                    "03 / 03"
                                }
                                h4 { class: "m-0 text-base font-semibold text-foreground",
                                    "Slide 3: Accessibility"
                                }
                                p { class: "m-0 max-w-xs text-xs text-foreground-muted",
                                    "WAI-ARIA roles, roving focus, and keyboard controls out of the box."
                                }
                            }
                        }
                    }
                }
                div { class: "mt-3 flex items-center justify-between",
                    Carousel::Previous {}
                    Carousel::Indicators {
                        Carousel::Indicator { index: 0 }
                        Carousel::Indicator { index: 1 }
                        Carousel::Indicator { index: 2 }
                    }
                    Carousel::Next {}
                }
            }
            p {
                class: "m-0 h-5 text-center font-mono text-xs tabular-nums text-foreground-muted",
                "data-carousel-demo-index": "{index()}",
                "Active slide: {index() + 1}"
            }
        }
    }
}
