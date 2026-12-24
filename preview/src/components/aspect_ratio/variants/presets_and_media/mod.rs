use dioxus::prelude::*;
use dioxus_components::aspect_ratio::AspectRatio;

const PRESETS: &[(&str, f64, &str)] = &[
    ("21:9", 21.0 / 9.0, "Ultrawide"),
    ("16:9", 16.0 / 9.0, "Widescreen"),
    ("4:3", 4.0 / 3.0, "Classic"),
    ("1:1", 1.0, "Square"),
    ("3:4", 3.0 / 4.0, "Portrait"),
];

const FIT_MODES: &[&str] = &["cover", "contain", "fill"];

#[component]
pub fn Demo() -> Element {
    let mut selected_preset = use_signal(|| 1usize);
    let mut fit_mode = use_signal(|| "cover");

    let (label, ratio, description) = PRESETS[selected_preset()];
    let fit = fit_mode();

    rsx! {
        div {
            id: "w3-aspect-ratio-root",
            class: "w-full max-w-2xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground",
                        "Aspect Ratio Presets & Object Fit"
                    }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Switch between standard ratios and inspect how media adapts via object_fit."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "{ratio:.2}:1 · {description}"
                }
            }

            div { class: "mb-4 flex flex-wrap items-center justify-between gap-3",
                div { class: "flex flex-wrap items-center gap-1 rounded-lg border border-border bg-surface-subtle p-1",
                    for (idx, (preset_label, _, _)) in PRESETS.iter().enumerate() {
                        button {
                            r#type: "button",
                            class: if selected_preset() == idx { "rounded-md bg-surface px-2.5 py-1 text-xs font-medium text-foreground shadow-xs" } else { "rounded-md px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground" },
                            onclick: move |_| selected_preset.set(idx),
                            "{preset_label}"
                        }
                    }
                }
                div { class: "flex items-center gap-1.5",
                    span { class: "text-xs text-foreground-subtle", "Fit:" }
                    for mode in FIT_MODES {
                        button {
                            r#type: "button",
                            class: if fit == *mode { "rounded-md border border-border-strong bg-surface-elevated px-2 py-1 font-mono text-[11px] font-medium text-foreground" } else { "rounded-md border border-border bg-surface-subtle px-2 py-1 font-mono text-[11px] text-foreground-muted hover:text-foreground" },
                            onclick: move |_| fit_mode.set(mode),
                            "{mode}"
                        }
                    }
                }
            }

            div {
                id: "w3-aspect-ratio-stage",
                class: "mx-auto w-full max-w-md overflow-hidden rounded-lg border border-border bg-surface-subtle",
                AspectRatio {
                    ratio,
                    object_fit: Some(fit.to_string()),
                    div {
                        class: "relative flex h-full w-full flex-col items-center justify-center p-4 text-center",
                        style: "background: linear-gradient(135deg, var(--primary-color-3), var(--primary-color-5));",
                        span { class: "font-mono text-lg font-semibold text-foreground",
                            "{label}"
                        }
                        span { class: "mt-1 text-xs text-foreground-muted",
                            "{description} · object-fit: {fit}"
                        }
                    }
                }
            }

            div { class: "mt-5 grid grid-cols-3 gap-3 border-t border-border pt-4",
                for (card_label, card_ratio, card_desc) in [
                    ("16:9", 16.0 / 9.0, "Video"),
                    ("4:3", 4.0 / 3.0, "Photo"),
                    ("1:1", 1.0, "Avatar"),
                ] {
                    div { class: "flex flex-col gap-1.5",
                        div { class: "overflow-hidden rounded-md border border-border bg-surface-subtle",
                            AspectRatio { ratio: card_ratio,
                                div {
                                    class: "flex h-full w-full items-center justify-center font-mono text-xs font-medium text-foreground",
                                    style: "background: var(--primary-color-2);",
                                    "{card_label}"
                                }
                            }
                        }
                        span { class: "text-center text-[11px] text-foreground-subtle",
                            "{card_desc}"
                        }
                    }
                }
            }
        }
    }
}
