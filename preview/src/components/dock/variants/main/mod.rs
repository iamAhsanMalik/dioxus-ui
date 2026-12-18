use super::super::component::{
    Dock, DockCloseButton, DockHeader, DockOrientation, DockPane, DockPanel, DockSplit, DockTab,
    DockTabList, DockZoomButton,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "width: 100%; max-width: 44rem;",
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
                        DockPanel { tab_id: "files".to_string(), "src/main.rs, Cargo.toml" }
                        DockPanel { tab_id: "outline".to_string(), "fn main(), struct App" }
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
                        DockPanel { tab_id: "main".to_string(), "Editor canvas for main.rs" }
                        DockPanel { tab_id: "notes".to_string(), "Release checklist notes" }
                    }
                }
            }
        }
    }
}
