use dioxus::prelude::*;
use dioxus_components::resizable::{ResizableGroup, ResizableHandle, ResizablePanel};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Split Workspace" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Drag the divider or focus it and press Left / Right arrow keys."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "50 / 50"
                }
            }
            div { class: "h-48 w-full overflow-hidden rounded-lg border border-border bg-surface-subtle",
                ResizableGroup { default_sizes: vec![50.0, 50.0],
                    ResizablePanel { index: 0, min_size: 20.0, max_size: 80.0,
                        div { class: "flex h-full flex-col justify-between p-4",
                            div {
                                span { class: "text-xs font-semibold text-foreground", "Left Panel" }
                                p { class: "mt-1 text-xs text-foreground-muted",
                                    "File explorer and workspace navigation."
                                }
                            }
                            span { class: "font-mono text-[11px] text-foreground-subtle",
                                "min 20% · max 80%"
                            }
                        }
                    }
                    ResizableHandle { index: 0 }
                    ResizablePanel { index: 1, min_size: 20.0, max_size: 80.0,
                        div { class: "flex h-full flex-col justify-between p-4",
                            div {
                                span { class: "text-xs font-semibold text-foreground", "Right Panel" }
                                p { class: "mt-1 text-xs text-foreground-muted",
                                    "Live component preview and inspector."
                                }
                            }
                            span { class: "font-mono text-[11px] text-foreground-subtle",
                                "Keyboard & pointer drag"
                            }
                        }
                    }
                }
            }
        }
    }
}
