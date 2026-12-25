use dioxus::prelude::*;
use dioxus_components::Carousel;

const SLIDES: &[(&str, &str, &str, &str, &str)] = &[
    (
        "01 / 03",
        "Architecture",
        "Slide 1: Overview",
        "89 composable Rust UI primitives built for web, desktop, and mobile.",
        "89 primitives · Zero JS runtime",
    ),
    (
        "02 / 03",
        "Reactivity",
        "Slide 2: Performance",
        "Fine-grained reactive signals with zero unnecessary subtree re-renders.",
        "Sub-millisecond diffing · WASM-ready",
    ),
    (
        "03 / 03",
        "Standards",
        "Slide 3: Accessibility",
        "WAI-ARIA roles, roving focus, and keyboard controls out of the box.",
        "WCAG 2.2 AA · Full keyboard parity",
    ),
];

#[component]
pub fn Demo() -> Element {
    let mut index = use_signal(|| 0usize);
    let active = SLIDES[index().min(SLIDES.len() - 1)];

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Release Spotlight" }
                    span { class: "text-xs text-foreground-muted",
                        "Looping carousel with ARIA tabs and keyboard arrows"
                    }
                }
                span {
                    class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-xs tabular-nums text-foreground-muted",
                    style: "white-space: nowrap;",
                    "{active.0}"
                }
            }
            Carousel::Root {
                count: 3usize,
                index: index(),
                on_index_change: move |next| index.set(next),
                loop_slides: true,
                Carousel::Viewport {
                    Carousel::Track {
                        for (idx , (num , tag , title , desc , metric)) in SLIDES.iter().enumerate() {
                            Carousel::Slide { index: idx,
                                div {
                                    class: "rounded-lg border border-border bg-surface-subtle px-6 text-center",
                                    style: "height: 11.5rem; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 0.5rem;",
                                    div { style: "display: flex; align-items: center; gap: 0.5rem;",
                                        span { class: "font-mono text-xs font-medium text-foreground-subtle",
                                            "{num}"
                                        }
                                        span { class: "rounded-full border border-border bg-surface px-2 py-0.5 text-[11px] font-medium text-foreground-muted",
                                            "{tag}"
                                        }
                                    }
                                    h4 { class: "m-0 text-base font-semibold text-foreground",
                                        "{title}"
                                    }
                                    p {
                                        class: "m-0 text-xs text-foreground-muted",
                                        style: "max-width: 22rem; line-height: 1.5;",
                                        "{desc}"
                                    }
                                    span { class: "mt-1 rounded-md border border-border bg-surface px-2.5 py-1 font-mono text-[11px] text-foreground-subtle",
                                        "{metric}"
                                    }
                                }
                            }
                        }
                    }
                }
                div { style: "margin-top: 0.75rem; display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                    Carousel::Previous {}
                    Carousel::Indicators {
                        Carousel::Indicator { index: 0 }
                        Carousel::Indicator { index: 1 }
                        Carousel::Indicator { index: 2 }
                    }
                    Carousel::Next {}
                }
            }
            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                p {
                    class: "m-0 font-mono text-xs tabular-nums text-foreground-muted",
                    "data-carousel-demo-index": "{index()}",
                    "Active slide: {index() + 1}"
                }
                span { class: "text-xs font-medium text-foreground", "{active.1}" }
            }
        }
    }
}
