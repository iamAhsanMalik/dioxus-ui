use dioxus::prelude::*;
use dioxus_components::dock::DockOrientation;
use dioxus_components::Dock;

#[component]
pub fn Demo() -> Element {
    let mut orientation = use_signal(|| DockOrientation::Horizontal);

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 42rem; display: flex; flex-direction: column; gap: 0.85rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "IDE Workspace Dock" }
                    span { class: "text-xs text-foreground-subtle",
                        "Switch tabs with Arrow keys, zoom panes, or close notes.md."
                    }
                }
                div { style: "display: inline-flex; gap: 0.25rem;",
                    button {
                        r#type: "button",
                        style: pill_style(orientation() == DockOrientation::Horizontal),
                        onclick: move |_| orientation.set(DockOrientation::Horizontal),
                        "Horizontal"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(orientation() == DockOrientation::Vertical),
                        onclick: move |_| orientation.set(DockOrientation::Vertical),
                        "Vertical"
                    }
                }
            }

            // Preserves all Playwright dock.spec.ts anchors (files/outline, main.rs/notes.md, Zoom editor pane, Close notes tab)
            Dock::Root {
                Dock::Split {
                    id: "workspace".to_string(),
                    orientation: orientation(),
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
                                span { "src/lib.rs" }
                                span { "Cargo.toml" }
                            }
                        }
                        Dock::Panel { tab_id: "outline".to_string(),
                            div { class: "flex flex-col gap-1 font-mono text-xs text-foreground-muted",
                                span { "fn main()" }
                                span { "struct App" }
                                span { "fn render_dock()" }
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
                            div { class: "flex flex-col gap-1 font-mono text-xs text-foreground-muted",
                                span { "Editor canvas for main.rs" }
                                span { class: "text-foreground-subtle", "dioxus::launch(App);" }
                            }
                        }
                        Dock::Panel { tab_id: "notes".to_string(),
                            div { class: "flex flex-col gap-1 text-xs text-foreground-muted",
                                span { "Release checklist notes" }
                                span { class: "text-foreground-subtle", "- Verify WCAG 2.2 AA & zero CLS" }
                            }
                        }
                    }
                }
            }
        }
    }
}
