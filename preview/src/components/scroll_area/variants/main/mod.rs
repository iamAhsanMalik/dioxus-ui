use dioxus::prelude::*;
use dioxus_components::scroll_area::*;
use dioxus_primitives::ScrollArea::ScrollDirection;

const VERSIONS: &[(&str, &str, &str, &str)] = &[
    ("v0.8.12", "UI", "Tailwind v4 design tokens for preview demos", "2h ago"),
    ("v0.8.11", "UI", "DataGrid inline editing & CSV export support", "1d ago"),
    ("v0.8.10", "UI", "Smooth open/close transitions for overlays", "3d ago"),
    ("v0.8.9", "UI", "ContextMenu viewport clamping near edges", "5d ago"),
    ("v0.8.8", "UI", "Combobox preserves selected label on reopen", "1w ago"),
    ("v0.8.7", "UI", "Form, FormField, and validation messages", "1w ago"),
    ("v0.8.6", "Core", "VirtualList adaptive height stabilization", "2w ago"),
    ("v0.8.5", "A11y", "TagGroup keyboard Delete & roving focus", "2w ago"),
    ("v0.8.4", "A11y", "DragAndDropList live-region announcements", "3w ago"),
    ("v0.8.3", "A11y", "TreeView arrow navigation & selection", "3w ago"),
    ("v0.8.2", "A11y", "Carousel loop wrapping & tab indicators", "1mo ago"),
    ("v0.8.1", "A11y", "GridLayout keyboard resize & move controls", "1mo ago"),
    ("v0.8.0", "Core", "Dioxus 0.8 runtime compatibility upgrade", "1mo ago"),
    ("v0.7.9", "A11y", "WCAG 2.2 AA contrast & focus ring audit", "2mo ago"),
    ("v0.7.8", "Core", "Command palette fuzzy filtering improvements", "2mo ago"),
    ("v0.7.7", "A11y", "Sheet & Drawer focus trap hardening", "2mo ago"),
];

const FILTERS: &[&str] = &["All", "UI", "A11y", "Core"];

#[component]
pub fn Demo() -> Element {
    let mut filter = use_signal(|| "All");
    let filtered: Vec<_> = VERSIONS
        .iter()
        .copied()
        .filter(|(_, tag, _, _)| filter() == "All" || *tag == filter())
        .collect();

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 0.75rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Release History" }
                    span { class: "text-xs text-foreground-muted",
                        "Keyboard-focusable vertical scroll viewport"
                    }
                }
                span {
                    class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-xs tabular-nums text-foreground-muted",
                    style: "white-space: nowrap;",
                    "{filtered.len()} releases"
                }
            }
            div { style: "display: flex; flex-wrap: wrap; gap: 0.375rem;",
                for cat in FILTERS.iter().copied() {
                    button {
                        r#type: "button",
                        class: if filter() == cat { "rounded-md border border-border bg-foreground px-2.5 py-1 text-xs font-medium text-background" } else { "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs font-medium text-foreground-muted" },
                        style: "cursor: pointer; white-space: nowrap;",
                        onclick: move |_| filter.set(cat),
                        "{cat}"
                    }
                }
            }
            ScrollArea {
                class: "w-full rounded-lg border border-border bg-surface-subtle",
                height: "15.5rem",
                direction: ScrollDirection::Vertical,
                tabindex: "0",
                div { class: "divide-y divide-border px-3.5",
                    for (version , tag , summary , date) in filtered.iter() {
                        div {
                            class: "py-2.5",
                            style: "display: flex; align-items: flex-start; justify-content: space-between; gap: 0.75rem;",
                            div { style: "min-width: 0; display: flex; flex-direction: column; gap: 0.25rem;",
                                div { style: "display: flex; align-items: center; gap: 0.5rem;",
                                    span { class: "font-mono text-xs font-semibold text-foreground",
                                        "{version}"
                                    }
                                    span { class: "rounded border border-border bg-surface px-1.5 py-0.5 font-mono text-[10px] font-medium text-foreground-muted",
                                        "{tag}"
                                    }
                                }
                                p { class: "m-0 truncate text-xs text-foreground-muted",
                                    "{summary}"
                                }
                            }
                            span {
                                class: "text-[11px] text-foreground-subtle",
                                style: "flex-shrink: 0; white-space: nowrap;",
                                "{date}"
                            }
                        }
                    }
                }
            }
        }
    }
}
