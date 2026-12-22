use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::command::*;

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);
    let mut picked = use_signal(|| "None".to_string());

    rsx! {
        div { style: "display: flex; align-items: center; gap: 0.85rem;",
            Button { variant: ButtonVariant::Primary, onclick: move |_| open.set(true), "Open Command Dialog (⌘K)" }
            span { style: "font-size: 0.82rem; color: var(--secondary-color-5);", "Picked: {picked}" }

            CommandDialog {
                open: open(),
                on_open_change: move |v| open.set(v),
                Command {
                    on_select: move |v| {
                        picked.set(v);
                        open.set(false);
                    },
                    CommandInput { placeholder: "Jump to block or action...".to_string(), shortcut_hint: Some("ESC".to_string()) }
                    CommandList {
                        CommandEmpty { "No commands found." }
                        CommandGroup {
                            CommandGroupLabel { "Studio Actions" }
                            CommandItem {
                                value: "insert_hero".to_string(),
                                badge: Some("Block".to_string()),
                                shortcut: Some("/".to_string()),
                                description: Some("Add exp/hero section to canvas".to_string()),
                                "Insert Hero Showcase"
                            }
                            CommandItem {
                                value: "publish".to_string(),
                                shortcut: Some("⌘P".to_string()),
                                "Publish Zero-JS Site"
                            }
                        }
                        CommandSeparator {}
                        CommandGroup {
                            CommandGroupLabel { "Danger Zone" }
                            CommandItem {
                                value: "reset_template".to_string(),
                                intent: CommandItemIntent::Destructive,
                                "Reset to Default Template"
                            }
                        }
                    }
                    CommandFooter { "↑↓ Navigate · ↵ Select · Esc Close" }
                }
            }
        }
    }
}
