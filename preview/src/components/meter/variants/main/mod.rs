use dioxus::prelude::*;
use dioxus_components::Meter;

#[component]
pub fn Demo() -> Element {
    let mut usage = use_signal(|| 72.0f64);
    let current = usage();

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-4",
            Meter::Root { value: current, min: 0.0, max: 100.0,
                Meter::Label { "Storage Used" }
                Meter::Value {}
                Meter::Track { Meter::Indicator {} }
            }
            div { class: "flex items-center justify-between gap-3",
                span { class: "font-mono text-xs tabular-nums text-foreground-muted",
                    "{current as u32} GB / 100 GB"
                }
                div { class: "flex items-center gap-1.5",
                    for preset in [28.0f64, 72.0f64, 94.0f64] {
                        button {
                            r#type: "button",
                            class: if (current - preset).abs() < 0.5 { "rounded-md border border-border-strong bg-surface-elevated px-2.5 py-1 font-mono text-xs font-medium tabular-nums text-foreground" } else { "rounded-md border border-border bg-surface-subtle px-2.5 py-1 font-mono text-xs font-medium tabular-nums text-foreground-muted transition-colors hover:bg-surface-hover hover:text-foreground" },
                            onclick: move |_| usage.set(preset),
                            "{preset as u32}%"
                        }
                    }
                }
            }
        }
    }
}
