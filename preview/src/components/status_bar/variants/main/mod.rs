use dioxus::prelude::*;
use dioxus_components::status_bar::{
    StatusBar, StatusBarItem, StatusBarSection, StatusBarSeparator, StatusSectionAlign,
};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-2xl rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Editor Status Bar" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Start- and end-aligned telemetry slots for desktop and IDE shells."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "src/main.rs"
                }
            }
            div { class: "overflow-hidden rounded-lg border border-border bg-surface-subtle",
                div { class: "border-b border-border px-4 py-3 font-mono text-xs text-foreground-muted",
                    "fn main() {{ dioxus::launch(App); }}"
                }
                StatusBar {
                    StatusBarSection { align: StatusSectionAlign::Start,
                        StatusBarItem { "Branch: main" }
                        StatusBarItem { "0 Errors" }
                    }
                    StatusBarSeparator {}
                    StatusBarSection { align: StatusSectionAlign::End,
                        StatusBarItem { "Ln 42, Col 8" }
                        StatusBarItem { "UTF-8" }
                    }
                }
            }
        }
    }
}
