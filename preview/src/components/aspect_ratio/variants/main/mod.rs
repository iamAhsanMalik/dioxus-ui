use dioxus::prelude::*;
use dioxus_components::aspect_ratio::AspectRatio;

#[component]
pub fn Demo() -> Element {
    let mut ratio_choice = use_signal(|| "4:3");
    let (ratio, width_class) = match ratio_choice() {
        "16:9" => (16.0 / 9.0, "w-full max-w-sm"),
        "1:1" => (1.0, "w-44"),
        _ => (4.0 / 3.0, "w-60"),
    };

    rsx! {
        div { class: "flex w-full max-w-md flex-col items-center gap-4",
            div { class: "flex w-full items-center justify-between gap-3",
                span { class: "text-sm font-medium text-foreground", "Media Frame" }
                div { class: "flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                    for opt in ["16:9", "4:3", "1:1"] {
                        button {
                            r#type: "button",
                            class: if ratio_choice() == opt { "rounded-md bg-surface px-2.5 py-1 text-xs font-medium text-foreground shadow-xs" } else { "rounded-md px-2.5 py-1 text-xs font-medium text-foreground-muted transition-colors hover:text-foreground" },
                            onclick: move |_| ratio_choice.set(opt),
                            "{opt}"
                        }
                    }
                }
            }
            div { class: "flex h-48 w-full items-center justify-center",
                div { class: "{width_class} overflow-hidden rounded-lg border border-border",
                    AspectRatio { ratio,
                        div {
                            class: "flex h-full w-full flex-col items-center justify-center gap-1 bg-surface-subtle p-4 text-center",
                            style: "background: linear-gradient(135deg, var(--primary-color-3), var(--primary-color-5));",
                            span { class: "font-mono text-base font-semibold tabular-nums text-foreground",
                                "{ratio_choice()}"
                            }
                            span { class: "text-xs text-foreground-muted",
                                "Aspect-locked container"
                            }
                        }
                    }
                }
            }
        }
    }
}
