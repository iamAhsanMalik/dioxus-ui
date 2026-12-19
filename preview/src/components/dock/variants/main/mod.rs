use dioxus::prelude::*;
use dioxus_components::Dock;
use dioxus_components::dock::{Dock, DockOrientation};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-2xl rounded-xl border border-border bg-surface-subtle p-4",
            Dock::Root {
                Dock::Split {
                    id: "workspace".to_string(),
                    orientation: DockOrientation::Horizontal,
                    Dock::Pane {
                        id: "explorer".to_string(),
                        default_tab: "files".to_string(),
                        Dock::Header {
                            Dock::TabList {
                                Dock::Tab { id: "files".to_string(), "Files" }
                                Dock::Tab { id: "outline".to_string(), "Outline" }
                            }
                            Dock::ZoomButton {}
                        }
                        Dock::Panel { tab_id: "files".to_string(),
                            div { class: "flex flex-col gap-1 font-mono text-xs text-foreground-muted",
                                span { "src/main.rs" }
                                span { "Cargo.toml" }
                            }
                        }
                        Dock::Panel { tab_id: "outline".to_string(),
                            div { class: "flex flex-col gap-1 font-mono text-xs text-foreground-muted",
                                span { "fn main()" }
                                span { "struct App" }
                            }
                        }
                    }
                    Dock::Pane {
                        id: "editor".to_string(),
                        default_tab: "main".to_string(),
                        Dock::Header {
                            Dock::TabList {
                                Dock::Tab { id: "main".to_string(), "main.rs" }
                                Dock::Tab { id: "notes".to_string(), "notes.md" }
                                Dock::CloseButton {
                                    tab_id: "notes".to_string(),
                                    aria_label: "Close notes tab".to_string(),
                                }
                            }
                            Dock::ZoomButton { aria_label: "Zoom editor pane".to_string() }
                        }
                        Dock::Panel { tab_id: "main".to_string(),
                            div { class: "font-mono text-xs text-foreground-muted",
                                "Editor canvas for main.rs"
                            }
                        }
                        Dock::Panel { tab_id: "notes".to_string(),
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
