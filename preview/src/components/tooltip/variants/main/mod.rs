use dioxus::prelude::*;
use dioxus_components::Tooltip;
use dioxus_components::tooltip::Tooltip;
use dioxus_primitives::ContentSide;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-2 rounded-xl border border-border bg-surface-subtle p-6",
            Tooltip::Root {
                Tooltip::Trigger { class: "inline-flex items-center gap-2 rounded-lg border border-border bg-surface px-3.5 py-2 text-sm font-medium text-foreground",
                    span { "Rich content" }
                    kbd { class: "rounded border border-border bg-surface-elevated px-1.5 py-0.5 text-[11px] text-foreground-subtle",
                        "⌘K"
                    }
                }
                Tooltip::Content { side: ContentSide::Left, style: "width: 220px;",
                    div { class: "flex flex-col gap-1",
                        div { class: "flex items-center justify-between gap-2",
                            h4 { class: "m-0 text-xs font-semibold text-foreground", "Command Palette" }
                            span { class: "text-[11px] text-foreground-subtle", "⌘K" }
                        }
                        p { class: "m-0 text-xs leading-relaxed text-foreground-muted",
                            "Search all 81 components, jump to docs, or switch themes without leaving the keyboard."
                        }
                    }
                }
            }
            span { class: "text-xs text-foreground-subtle", "Hover or press Tab to inspect" }
        }
    }
}
