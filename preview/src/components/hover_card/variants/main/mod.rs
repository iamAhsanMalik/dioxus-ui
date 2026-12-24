use dioxus::prelude::*;
use dioxus_components::HoverCard;
use dioxus_primitives::ContentSide;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex items-start justify-center p-6", style: "min-height: 240px; padding-top: 2rem;",
            HoverCard::Root {
                HoverCard::Trigger { class: "inline-flex items-center gap-1.5 rounded-full border border-border bg-surface-subtle px-3.5 py-1.5 text-sm font-medium text-foreground transition-colors hover:bg-surface-hover",
                    span { class: "inline-block h-2 w-2 rounded-full bg-[var(--dx-accent)]" }
                    span { "Dioxus" }
                }
                HoverCard::Content { side: ContentSide::Bottom,
                    div { class: "flex w-72 flex-col gap-3 p-4 text-left",
                        div { class: "flex items-center gap-3",
                            div { class: "flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border border-border bg-surface-elevated text-sm font-bold text-foreground",
                                "DX"
                            }
                            div { class: "flex flex-col",
                                span { class: "text-sm font-semibold text-foreground", "Dioxus" }
                                span { class: "text-xs text-foreground-subtle", "@DioxusLabs · Rust UI" }
                            }
                        }
                        p { class: "m-0 text-xs leading-relaxed text-foreground-muted",
                            "The Rust framework for fullstack web, desktop, and mobile apps with instant hot-reloading and native performance."
                        }
                        div { class: "flex items-center gap-4 border-t border-border pt-2.5 text-xs text-foreground-subtle",
                            span { "100% Rust" }
                            span { "WASM · Desktop · Mobile" }
                        }
                    }
                }
            }
        }
    }
}
