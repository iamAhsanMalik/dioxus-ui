use dioxus::prelude::*;
use dioxus_components::dock::{
    Dock, DockCloseButton, DockHeader, DockOrientation, DockPane, DockPanel, DockSplit, DockTab,
    DockTabList, DockZoomButton,
};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-2xl rounded-xl border border-border bg-surface-subtle p-4",
            Dock {
                DockSplit {
                    id: "workspace".to_string(),
                    orientation: DockOrientation::Horizontal,
                    DockPane {
                        id: "explorer".to_string(),
                        default_tab: "files".to_string(),
                        DockHeader {
                            DockTabList {
                                DockTab { id: "files".to_string(), "Files" }
                                DockTab { id: "outline".to_string(), "Outline" }
                            }
                            DockZoomButton {}
                        }
                        DockPanel { tab_id: "files".to_string(),
                            div { class: "flex flex-col gap-1 font-mono text-xs text-foreground-muted",
                                span { "src/main.rs" }
                                span { "Cargo.toml" }
                            }
                        }
                        DockPanel { tab_id: "outline".to_string(),
                            div { class: "flex flex-col gap-1 font-mono text-xs text-foreground-muted",
                                span { "fn main()" }
                                span { "struct App" }
                            }
                        }
                    }
                    DockPane {
                        id: "editor".to_string(),
                        default_tab: "main".to_string(),
                        DockHeader {
                            DockTabList {
                                DockTab { id: "main".to_string(), "main.rs" }
                                DockTab { id: "notes".to_string(), "notes.md" }
                                DockCloseButton {
                                    tab_id: "notes".to_string(),
                                    aria_label: "Close notes tab".to_string(),
                                }
                            }
                            DockZoomButton { aria_label: "Zoom editor pane".to_string() }
                        }
                        DockPanel { tab_id: "main".to_string(),
                            div { class: "font-mono text-xs text-foreground-muted",
                                "Editor canvas for main.rs"
                            }
                        }
                        DockPanel { tab_id: "notes".to_string(),
                            div { class: "text-xs text-foreground-muted",
                                "Release checklist notes"
                            }
                        }
                    }
                }
            }
        }
    }
}
