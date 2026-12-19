use dioxus::prelude::*;
use dioxus_components::meter::{Meter, MeterIndicator, MeterLabel, MeterTrack, MeterValue};

#[component]
pub fn Demo() -> Element {
    let mut usage = use_signal(|| 72.0f64);
    let current = usage();
    let (status_label, status_class) = if current >= 90.0 {
        ("Critical", "text-danger")
    } else if current >= 70.0 {
        ("Near limit", "text-foreground-muted")
    } else {
        ("Healthy", "text-foreground-muted")
    };

    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Cloud Workspace Quota" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "{current as u32} GB of 100 GB allocated"
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium {status_class}",
                    "{status_label}"
                }
            }
            Meter { value: current, min: 0.0, max: 100.0,
                MeterLabel { "Storage Used" }
                MeterValue {}
                MeterTrack { MeterIndicator {} }
            }
            div { class: "mt-4 flex items-center justify-between border-t border-border pt-3",
                span { class: "text-xs text-foreground-subtle", "Simulate usage" }
                div { class: "flex items-center gap-1.5",
                    for preset in [28.0f64, 72.0f64, 94.0f64] {
                        button {
                            r#type: "button",
                            class: if (current - preset).abs() < 0.5 { "rounded-md border border-border-strong bg-surface-elevated px-2.5 py-1 text-xs font-medium text-foreground" } else { "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground-muted transition-colors hover:bg-surface-hover hover:text-foreground" },
                            onclick: move |_| usage.set(preset),
                            "{preset as u32}%"
                        }
                    }
                }
            }
        }
    }
}
