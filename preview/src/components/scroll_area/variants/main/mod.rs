use dioxus::prelude::*;
use dioxus_components::scroll_area::*;
use dioxus_primitives::ScrollArea::ScrollDirection;

const VERSIONS: &[(&str, &str, &str)] = &[
    ("v0.8.12", "Tailwind v4 design tokens for preview demos", "2h ago"),
    ("v0.8.11", "DataGrid inline editing & CSV export support", "1d ago"),
    ("v0.8.10", "Smooth open/close transitions for overlays", "3d ago"),
    ("v0.8.9", "ContextMenu viewport clamping near edges", "5d ago"),
    ("v0.8.8", "Combobox preserves selected label on reopen", "1w ago"),
    ("v0.8.7", "Form, FormField, and validation messages", "1w ago"),
    ("v0.8.6", "VirtualList adaptive height stabilization", "2w ago"),
    ("v0.8.5", "TagGroup keyboard Delete & roving focus", "2w ago"),
    ("v0.8.4", "DragAndDropList live-region announcements", "3w ago"),
    ("v0.8.3", "TreeView arrow navigation & selection", "3w ago"),
    ("v0.8.2", "Carousel loop wrapping & tab indicators", "1mo ago"),
    ("v0.8.1", "GridLayout keyboard resize & move controls", "1mo ago"),
    ("v0.8.0", "Dioxus 0.8 runtime compatibility upgrade", "1mo ago"),
    ("v0.7.9", "WCAG 2.2 AA contrast & focus ring audit", "2mo ago"),
    ("v0.7.8", "Command palette fuzzy filtering improvements", "2mo ago"),
    ("v0.7.7", "Sheet & Drawer focus trap hardening", "2mo ago"),
];

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-3 flex items-center justify-between gap-2",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Release History" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Custom-styled scrollable viewport with keyboard focus."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 text-[11px] font-medium text-foreground-muted",
                    "{VERSIONS.len()} releases"
                }
            }
            ScrollArea {
                class: "w-full rounded-lg border border-border bg-surface-subtle",
                height: "15rem",
                direction: ScrollDirection::Vertical,
                tabindex: "0",
                div { class: "divide-y divide-border px-3.5",
                    for (version , summary , date) in VERSIONS.iter() {
                        div { class: "flex items-start justify-between gap-3 py-2.5",
                            div { class: "min-w-0",
                                span { class: "font-mono text-xs font-semibold text-foreground",
                                    "{version}"
                                }
                                p { class: "mt-0.5 truncate text-xs text-foreground-muted",
                                    "{summary}"
                                }
                            }
                            span { class: "shrink-0 text-[11px] text-foreground-subtle",
                                "{date}"
                            }
                        }
                    }
                }
            }
        }
    }
}
