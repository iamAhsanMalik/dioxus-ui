use dioxus::prelude::*;
use dioxus_components::aspect_ratio::AspectRatio;

#[component]
pub fn Demo() -> Element {
    let mut ratio_choice = use_signal(|| "4:3");
    let (ratio, width_class, dims, use_case) = match ratio_choice() {
        "16:9" => (16.0 / 9.0, "w-full max-w-sm", "1280 × 720", "Widescreen video & hero banners"),
        "1:1" => (1.0, "w-44", "1080 × 1080", "Avatars, thumbnails & social cards"),
        _ => (4.0 / 3.0, "w-60", "1024 × 768", "Editorial photography & slides"),
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 30rem; display: flex; flex-direction: column; align-items: center; gap: 1rem;",

            div { style: "width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; flex-wrap: wrap;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Media Frame" }
                    span { class: "text-xs text-foreground-subtle", "{use_case}" }
                }
                div { class: "flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-0.5",
                    for opt in ["16:9", "4:3", "1:1"] {
                        button {
                            r#type: "button",
                            class: if ratio_choice() == opt { "rounded-md bg-surface px-2.5 py-1 text-xs font-semibold text-foreground shadow-xs" } else { "rounded-md px-2.5 py-1 text-xs font-medium text-foreground-muted transition-colors hover:text-foreground" },
                            onclick: move |_| ratio_choice.set(opt),
                            "{opt}"
                        }
                    }
                }
            }

            div { class: "flex h-52 w-full items-center justify-center rounded-lg border border-border bg-surface-subtle p-3",
                div { class: "{width_class} overflow-hidden rounded-lg border border-border shadow-sm",
                    AspectRatio { ratio,
                        div {
                            class: "flex h-full w-full flex-col items-center justify-center gap-1 p-4 text-center",
                            style: "background: linear-gradient(135deg, var(--primary-color-3), var(--primary-color-5));",
                            span { class: "font-mono text-base font-semibold tabular-nums text-foreground",
                                "{ratio_choice()}"
                            }
                            span { class: "font-mono text-xs text-foreground-muted", "{dims}" }
                        }
                    }
                }
            }
        }
    }
}
