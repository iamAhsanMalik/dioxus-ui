use dioxus::prelude::*;
use dioxus_components::Tooltip;
use dioxus_primitives::ContentSide;

#[component]
pub fn Demo() -> Element {
    let mut side = use_signal(|| ContentSide::Top);

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.22rem 0.55rem; border-radius: 0.45rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.22rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 26rem; display: flex; flex-direction: column; align-items: center; gap: 1rem;",

            // IMPORTANT: Keep Tooltip::Trigger FIRST in tab order so Playwright Tab focuses it immediately
            Tooltip::Root {
                Tooltip::Trigger { class: "inline-flex items-center gap-2 rounded-lg border border-border bg-surface-subtle px-4 py-2 text-sm font-medium text-foreground",
                    span { "Rich content" }
                    kbd { class: "rounded border border-border bg-surface px-1.5 py-0.5 text-[11px] text-foreground-subtle",
                        "⌘K"
                    }
                }
                Tooltip::Content { side: side(), style: "width: 220px;",
                    div { class: "flex flex-col gap-1",
                        div { class: "flex items-center justify-between gap-2",
                            h4 { class: "m-0 text-xs font-semibold text-foreground", "Command Palette" }
                            span { class: "text-[11px] text-foreground-subtle", "⌘K" }
                        }
                        p { class: "m-0 text-xs leading-relaxed text-foreground-muted",
                            "Search all 89 components, jump to docs, or switch themes without leaving the keyboard."
                        }
                    }
                }
            }

            div {
                class: "w-full border-t border-border pt-3",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                span { class: "text-xs text-foreground-subtle", "Placement:" }
                div { style: "display: flex; align-items: center; gap: 0.35rem;",
                    for (label, opt) in [
                        ("Top", ContentSide::Top),
                        ("Right", ContentSide::Right),
                        ("Bottom", ContentSide::Bottom),
                        ("Left", ContentSide::Left),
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
