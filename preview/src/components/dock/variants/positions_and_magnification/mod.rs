use dioxus::prelude::*;
use dioxus_components::Dock;
use dioxus_components::dock::{DockLayoutState, DockOrientation, encode_layout};

#[component]
pub fn Demo() -> Element {
    let mut orientation = use_signal(|| DockOrientation::Horizontal);
    let mut layout_state = use_signal(DockLayoutState::default);

    let encoded = encode_layout(&layout_state());
    let summary = if encoded.is_empty() {
        "Default layout (no overrides yet)".to_string()
    } else {
        encoded.replace('\n', " · ")
    };

    rsx! {
        div {
            id: "w3-dock-root",
            class: "w-full max-w-3xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex flex-wrap items-start justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground",
                        "Dock Orientations, Zoom & Serialized Layout"
                    }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Toggle split orientation, switch/close tabs, zoom panes, and inspect encode_layout()."
                    }
                }
                div { class: "flex items-center gap-1 rounded-lg border border-border bg-surface-subtle p-1",
                    button {
                        r#type: "button",
                        class: if orientation() == DockOrientation::Horizontal { "rounded-md bg-surface px-2.5 py-1 text-xs font-medium text-foreground shadow-xs" } else { "rounded-md px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground" },
                        onclick: move |_| orientation.set(DockOrientation::Horizontal),
                        "Horizontal"
                    }
                    button {
                        r#type: "button",
                        class: if orientation() == DockOrientation::Vertical { "rounded-md bg-surface px-2.5 py-1 text-xs font-medium text-foreground shadow-xs" } else { "rounded-md px-2.5 py-1 text-xs font-medium text-foreground-muted hover:text-foreground" },
                        onclick: move |_| orientation.set(DockOrientation::Vertical),
                        "Vertical"
                    }
                }
            }

            div { class: "rounded-lg border border-border bg-surface-subtle p-3",
                Dock::Root {
                    aria_label: "Multi-pane workspace dock demo".to_string(),
                    on_layout_change: move |next: DockLayoutState| layout_state.set(next),
                    Dock::Split {
                        id: "w3-dock-primary".to_string(),
                        orientation: orientation(),
                        default_ratio: 0.38,
                        Dock::Pane {
                            id: "w3-dock-nav".to_string(),
                            default_tab: "w3-tab-files".to_string(),
                            Dock::Header {
                                Dock::TabList { aria_label: "Navigator pane tabs".to_string(),
                                    Dock::Tab { id: "w3-tab-files".to_string(), "Files" }
                                    Dock::Tab { id: "w3-tab-search".to_string(), "Search" }
                                }
                                Dock::ZoomButton {}
                            }
                            Dock::Panel { tab_id: "w3-tab-files".to_string(),
                                div { class: "flex flex-col gap-1 font-mono text-xs text-foreground-muted",
                                    span { "src/app.rs" }
                                    span { "src/routes.rs" }
                                    span { "Cargo.toml" }
                                }
                            }
                            Dock::Panel { tab_id: "w3-tab-search".to_string(),
                                div { class: "text-xs text-foreground-muted",
                                    "3 matches in src/routes.rs"
                                }
                            }
                        }

                        Dock::Split {
                            id: "w3-dock-secondary".to_string(),
                            orientation: DockOrientation::Vertical,
                            default_ratio: 0.62,
                            Dock::Pane {
                                id: "w3-dock-editor".to_string(),
                                default_tab: "w3-tab-main".to_string(),
                                Dock::Header {
                                    Dock::TabList { aria_label: "Editor pane tabs".to_string(),
                                        Dock::Tab { id: "w3-tab-main".to_string(), "app.rs" }
                                        Dock::Tab { id: "w3-tab-diff".to_string(), "diff" }
                                        Dock::CloseButton {
                                            tab_id: "w3-tab-diff".to_string(),
                                            aria_label: "Close diff tab".to_string(),
                                        }
                                    }
                                    Dock::ZoomButton {}
                                }
                                Dock::Panel { tab_id: "w3-tab-main".to_string(),
                                    div { class: "font-mono text-xs text-foreground-muted",
                                        "pub fn app() -> Element {{ rsx! {{ Router {{}} }} }}"
                                    }
                                }
                                Dock::Panel { tab_id: "w3-tab-diff".to_string(),
                                    div { class: "font-mono text-xs text-foreground-muted",
                                        "+ Added nested Dock::Split preview"
                                    }
                                }
                            }
                            Dock::Pane {
                                id: "w3-dock-output".to_string(),
                                default_tab: "w3-tab-logs".to_string(),
                                Dock::Header {
                                    Dock::TabList { aria_label: "Output pane tabs".to_string(),
                                        Dock::Tab { id: "w3-tab-logs".to_string(), "Logs" }
                                    }
                                    Dock::ZoomButton {}
                                }
                                Dock::Panel { tab_id: "w3-tab-logs".to_string(),
                                    div { class: "font-mono text-[11px] text-foreground-muted",
                                        "[ready] listening on 127.0.0.1:8080"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div { class: "mt-3 border-t border-border pt-2.5",
                p { class: "font-mono text-[11px] text-foreground-subtle",
                    "encode_layout: {summary}"
                }
            }
        }
    }
}
