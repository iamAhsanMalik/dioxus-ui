use dioxus::prelude::*;
use dioxus_components::Kbd;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm items-center justify-between gap-4 rounded-lg border border-border bg-surface-subtle px-4 py-3",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-medium text-foreground", "Command Palette" }
                span { class: "text-xs text-foreground-muted",
                    "Jump to components or theme actions"
                }
            }
            Kbd::Group {
                Kbd::Root { "Ctrl" }
                Kbd::Root { "Shift" }
                Kbd::Root { "P" }
            }
        }
    }
}
