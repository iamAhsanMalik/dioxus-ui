use dioxus::prelude::*;
use dioxus_components::virtual_list::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div {
            class: "mx-auto w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 36rem; display: flex; flex-direction: column; gap: 0.75rem;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.125rem;",
                    span { class: "text-sm font-semibold text-foreground", "Virtualized Feed" }
                    span { class: "text-xs text-foreground-muted",
                        "Dynamic row heights with adaptive viewport windowing"
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.375rem;",
                    span {
                        class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-xs tabular-nums text-foreground-muted",
                        style: "white-space: nowrap;",
                        "2,000 rows"
                    }
                    span {
                        class: "rounded-full border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] tabular-nums text-foreground-subtle",
                        style: "white-space: nowrap;",
                        "buffer: 12"
                    }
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
                    let level = match idx % 3 {
                        0 => "INFO",
                        1 => "SYNC",
                        _ => "EDGE",
                    };
                    rsx! {
                        article { class: "rounded-lg border border-border bg-surface-subtle px-3.5 py-3",
                            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; margin-bottom: 0.25rem;",
                                h3 { class: "m-0 text-sm font-semibold text-foreground",
                                    "#{idx + 1} - Item {idx + 1}"
                                }
                                span { class: "rounded border border-border bg-surface px-1.5 py-0.5 font-mono text-[10px] font-medium text-foreground-muted",
                                    "{level}"
                                }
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
