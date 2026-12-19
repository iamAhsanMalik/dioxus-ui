use dioxus::prelude::*;
use dioxus_components::aspect_ratio::AspectRatio;

#[component]
pub fn Demo() -> Element {
    let mut ratio_choice = use_signal(|| "4:3");
    let ratio = match ratio_choice() {
        "16:9" => 16.0 / 9.0,
        "1:1" => 1.0,
        _ => 4.0 / 3.0,
    };

    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Media Frame" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Lock responsive containers to an exact aspect ratio."
                    }
                }
                div { class: "flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                    for opt in ["16:9", "4:3", "1:1"] {
                        button {
                            r#type: "button",
                            class: if ratio_choice() == opt { "rounded-md bg-surface px-2 py-1 text-xs font-medium text-foreground shadow-xs" } else { "rounded-md px-2 py-1 text-xs font-medium text-foreground-muted hover:text-foreground" },
                            onclick: move |_| ratio_choice.set(opt),
                            "{opt}"
                        }
                    }
                }
            }
            div { class: "overflow-hidden rounded-lg border border-border",
                AspectRatio { ratio,
                    div {
                        class: "flex h-full w-full flex-col items-center justify-center gap-1 bg-surface-subtle p-6 text-center",
                        style: "background: linear-gradient(135deg, var(--primary-color-3), var(--primary-color-5));",
                        span { class: "font-mono text-lg font-semibold text-foreground",
                            "{ratio_choice()}"
                        }
                        span { class: "text-xs text-foreground-muted",
                            "Responsive aspect-locked container"
                        }
                    }
                }
            }
        }
    }
}
