use dioxus::prelude::*;
use dioxus_components::marker::{Marker, MarkerBadge, MarkerLabel, MarkerVariant};

#[component]
pub fn Demo() -> Element {
    let mut active_source = use_signal(|| String::from("None"));

    rsx! {
        div { class: "w-full max-w-lg rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4",
                h3 { class: "text-sm font-semibold text-foreground", "Citations & Inline Markers" }
                p { class: "mt-0.5 text-xs text-foreground-muted",
                    "Interactive source citations and semantic status tags for AI outputs."
                }
            }
            div { class: "rounded-lg border border-border bg-surface-subtle p-3.5",
                p { class: "mb-3 text-xs leading-relaxed text-foreground",
                    "Dioxus 0.8 compiles reactive UI trees directly to WebAssembly, desktop, and mobile targets with headless ARIA primitives."
                }
                div { class: "flex flex-wrap items-center gap-2",
                    Marker {
                        variant: MarkerVariant::Citation,
                        index: Some(1),
                        interactive: true,
                        onclick: move |_| active_source.set("dioxus.dev".into()),
                        MarkerBadge { "1" }
                        MarkerLabel { "dioxus.dev" }
                    }
                    Marker {
                        variant: MarkerVariant::Success,
                        interactive: true,
                        onclick: move |_| active_source.set("verified".into()),
                        MarkerLabel { "Verified" }
                    }
                    Marker { variant: MarkerVariant::Warning,
                        MarkerLabel { "Beta API" }
                    }
                }
            }
            div { class: "mt-3 flex items-center justify-between border-t border-border pt-2.5 text-xs",
                p {
                    class: "font-mono text-foreground-muted",
                    "data-marker-active": "{active_source()}",
                    "Clicked: {active_source()}"
                }
                span { class: "text-[11px] text-foreground-subtle", "Click a pill" }
            }
        }
    }
}
