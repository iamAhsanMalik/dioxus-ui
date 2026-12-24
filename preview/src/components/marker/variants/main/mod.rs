use dioxus::prelude::*;
use dioxus_components::Marker;
use dioxus_components::marker::MarkerVariant;

#[component]
pub fn Demo() -> Element {
    let mut active_source = use_signal(|| String::from("None"));

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3",
            div { class: "rounded-lg border border-border bg-surface-subtle p-4",
                p { class: "mb-3 mt-0 text-xs leading-relaxed text-foreground",
                    "Dioxus 0.8 compiles reactive UI trees directly to WebAssembly, desktop, and mobile targets with headless ARIA primitives."
                }
                div { class: "flex flex-wrap items-center gap-2",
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
            p {
                class: "m-0 h-5 text-center font-mono text-xs text-foreground-muted",
                "data-marker-active": "{active_source()}",
                "Clicked: {active_source()}"
            }
        }
    }
}
