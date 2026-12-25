use dioxus::prelude::*;
use dioxus_components::marker::MarkerVariant;
use dioxus_components::Marker;

fn marker_note(source: &str) -> &'static str {
    match source {
        "dioxus.dev" => "Official Dioxus 0.8 documentation & cross-platform target matrix",
        "verified" => "Passed automated WCAG 2.2 AA and keyboard focus checks",
        _ => "Click any interactive citation or status marker to inspect details",
    }
}

#[component]
pub fn Demo() -> Element {
    let mut active_source = use_signal(|| String::from("None"));
    let note = marker_note(&active_source());

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 32rem; display: flex; flex-direction: column; gap: 0.875rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground",
                        "Grounded Citation Markers"
                    }
                    span { class: "text-xs text-foreground-muted",
                        "Inline source citations and semantic verification pills"
                    }
                }
                span {
                    class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] text-foreground-muted",
                    style: "white-space: nowrap;",
                    "3 markers"
                }
            }
            div { class: "rounded-lg border border-border bg-surface-subtle p-4",
                p {
                    class: "mb-3 mt-0 text-xs text-foreground",
                    style: "line-height: 1.6;",
                    "Dioxus 0.8 compiles reactive UI trees directly to WebAssembly, desktop, and mobile targets with headless ARIA primitives."
                }
                div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;",
                    Marker::Root {
                        variant: MarkerVariant::Citation,
                        index: Some(1),
                        interactive: true,
                        onclick: move |_| active_source.set("dioxus.dev".into()),
                        Marker::Badge { "1" }
                        Marker::Label { "dioxus.dev" }
                    }
                    Marker::Root {
                        variant: MarkerVariant::Success,
                        interactive: true,
                        onclick: move |_| active_source.set("verified".into()),
                        Marker::Label { "Verified" }
                    }
                    Marker::Root { variant: MarkerVariant::Warning,
                        Marker::Label { "Beta API" }
                    }
                }
            }
            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; flex-direction: column; gap: 0.25rem;",
                p {
                    class: "m-0 font-mono text-xs text-foreground-muted",
                    "data-marker-active": "{active_source()}",
                    "Clicked: {active_source()}"
                }
                span { class: "text-[11px] text-foreground-subtle", "{note}" }
            }
        }
    }
}
