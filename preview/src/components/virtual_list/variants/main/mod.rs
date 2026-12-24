use dioxus::prelude::*;
use dioxus_components::virtual_list::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-xl flex-col gap-2.5",
            div { class: "flex items-center justify-between px-0.5",
                span { class: "text-sm font-medium text-foreground", "Virtualized Feed" }
                span { class: "font-mono text-xs tabular-nums text-foreground-muted",
                    "2,000 rows"
                }
            }
            style {
                r#".dx-virtual-list-container {{
  position: relative;
  max-height: 28rem;
  contain: layout paint;
  overflow-y: auto;
}}"#
            }
            VirtualList {
                count: 2000usize,
                buffer: 12usize,
                // Estimate height based on content pattern (idx % 6 repeats)
                estimate_size: |idx| {
                    let base_height = 68;
                    let repeats: usize = idx % 6;
                    let lines = repeats.div_ceil(2);
                    let per_line = 20;
                    base_height + lines as u32 * per_line
                },
                render_item: move |idx: usize| {
                    let extra_text = "Extra content to vary row height. ".repeat(idx % 6);
                    rsx! {
                        article { class: "rounded-lg border border-border bg-surface-subtle px-3.5 py-3",
                            h3 { class: "mb-1 mt-0 text-sm font-semibold text-foreground",
                                "#{idx + 1} - Item {idx + 1}"
                            }
                            p { class: "m-0 text-xs text-foreground-muted",
                                "Virtualized row preview. Index = {idx}"
                            }
                            if !extra_text.is_empty() {
                                p { class: "mb-0 mt-1 text-xs leading-relaxed text-foreground-subtle",
                                    "{extra_text}"
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}
