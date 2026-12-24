use dioxus::prelude::*;
use dioxus_components::StatusBar;
use dioxus_components::status_bar::StatusSectionAlign;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-2xl overflow-hidden rounded-lg border border-border bg-surface-subtle",
            div { class: "border-b border-border px-4 py-3 font-mono text-xs text-foreground-muted",
                "fn main() {{ dioxus::launch(App); }}"
            }
            StatusBar::Root {
                StatusBar::Section { align: StatusSectionAlign::Start,
                    StatusBar::Item { "Branch: main" }
                    StatusBar::Item { "0 Errors" }
                }
                StatusBar::Separator {}
                StatusBar::Section { align: StatusSectionAlign::End,
                    StatusBar::Item { "Ln 42, Col 8" }
                    StatusBar::Item { "UTF-8" }
                }
            }
        }
    }
}
