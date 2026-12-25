use dioxus::prelude::*;
use dioxus_components::HoverCard;
use dioxus_primitives::ContentSide;

#[component]
pub fn Demo() -> Element {
    let mut side = use_signal(|| ContentSide::Bottom);

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; min-height: 15rem; display: flex; flex-direction: column; justify-content: space-between; gap: 1rem;",

            // Keep HoverCard::Trigger ("Dioxus") FIRST in tab order for Playwright hover-card.spec.ts
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                style: "display: flex; flex-direction: column; gap: 0.65rem;",
                div { style: "display: flex; align-items: center; gap: 0.5rem; flex-wrap: wrap;",
                    span { class: "text-xs text-foreground-muted", "Maintained with" }
                    HoverCard::Root {
                        HoverCard::Trigger { class: "inline-flex items-center gap-1.5 rounded-full border border-border bg-surface px-3 py-1 text-xs font-semibold text-foreground transition-colors hover:bg-surface-hover",
                            span { class: "inline-block h-2 w-2 rounded-full bg-[var(--dx-accent)]" }
                            span { "Dioxus" }
                        }
                        HoverCard::Content { side: side(),
                            div { class: "flex w-72 flex-col gap-3 p-4 text-left",
                                div { class: "flex items-center gap-3",
                                    div { class: "flex h-10 w-10 shrink-0 items-center justify-center rounded-lg border border-border bg-surface-elevated text-sm font-bold text-foreground",
                                        "DX"
                                    }
                                    div { class: "flex flex-col",
                                        span { class: "text-sm font-semibold text-foreground", "Dioxus" }
                                        span { class: "text-xs text-foreground-subtle",
                                            "@DioxusLabs · Rust UI"
                                        }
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
                    span { class: "text-xs text-foreground-muted", "0.8 primitives." }
                }
                span { class: "text-xs text-foreground-subtle",
                    "Hover the badge or press Tab to inspect profile card; Esc to dismiss."
                }
            }

            div {
                class: "border-t border-border pt-3",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-xs text-foreground-subtle", "Card Side:" }
                div { style: "display: inline-flex; gap: 0.3rem;",
                    for (label, opt) in [
                        ("Bottom", ContentSide::Bottom),
                        ("Top", ContentSide::Top),
                        ("Right", ContentSide::Right),
                    ] {
                        button {
                            r#type: "button",
                            style: pill_style(side() == opt),
                            onclick: move |_| side.set(opt),
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}
