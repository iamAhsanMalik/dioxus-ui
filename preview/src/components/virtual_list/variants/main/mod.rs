use dioxus::prelude::*;
use dioxus_components::virtual_list::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-xl flex-col gap-3 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Virtualized Feed" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "2,000 dynamic-height rows rendered smoothly with windowing."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-[11px] font-medium text-foreground-muted",
                    "2,000 rows"
                }
            }
            style {
                r#".dx-virtual-list-container {{
  position: relative;
  max-height: 36rem;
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
                            h3 { class: "mb-1 text-sm font-semibold text-foreground",
                                "#{idx + 1} - Item {idx + 1}"
                            }
                            p { class: "text-xs text-foreground-muted",
                                "Virtualized row preview. Index = {idx}"
                            }
                            if !extra_text.is_empty() {
                                p { class: "mt-1 text-xs leading-relaxed text-foreground-subtle",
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
