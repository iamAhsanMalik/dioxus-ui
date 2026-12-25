use dioxus::prelude::*;
use dioxus_components::Resizable;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "h-48 w-full max-w-xl overflow-hidden rounded-lg border border-border bg-surface-subtle",
            Resizable::Group { default_sizes: vec![50.0, 50.0],
                Resizable::Panel { index: 0, min_size: 20.0, max_size: 80.0,
                    div { class: "flex h-full flex-col justify-between p-4",
                        div {
                            span { class: "text-xs font-semibold text-foreground", "Left Panel" }
                            p { class: "mt-1 mb-0 text-xs text-foreground-muted",
                                "File explorer and workspace navigation."
                            }
                        }
                        span { class: "font-mono text-[11px] text-foreground-subtle",
                            "min 20% · max 80%"
                        }
                    }
                }
                Resizable::Handle { index: 0 }
                Resizable::Panel { index: 1, min_size: 20.0, max_size: 80.0,
                    div { class: "flex h-full flex-col justify-between p-4",
                        div {
                            span { class: "text-xs font-semibold text-foreground", "Right Panel" }
                            p { class: "mt-1 mb-0 text-xs text-foreground-muted",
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
