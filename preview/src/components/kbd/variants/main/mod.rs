use dioxus::prelude::*;
use dioxus_components::Kbd;
use dioxus_components::kbd::Kbd;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4",
                h3 { class: "text-sm font-semibold text-foreground", "Keyboard Shortcuts" }
                p { class: "mt-0.5 text-xs text-foreground-muted",
                    "Semantic keycap indicators for commands and toolbars."
                }
            }
            div { class: "flex items-center justify-between rounded-lg border border-border bg-surface-subtle px-3.5 py-3",
                div { class: "flex flex-col",
                    span { class: "text-xs font-medium text-foreground", "Open Command Palette" }
                    span { class: "text-[11px] text-foreground-muted",
                        "Jump to components, actions, or theme settings"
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
}
