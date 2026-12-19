use dioxus::prelude::*;
use dioxus_components::menubar::{
    Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarTrigger,
};

#[component]
pub fn Demo() -> Element {
    let mut last_action = use_signal(|| None::<String>);

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            Menubar {
                MenubarMenu { index: 0usize,
                    MenubarTrigger { "File" }
                    MenubarContent {
                        MenubarItem {
                            index: 0usize,
                            value: "new".to_string(),
                            on_select: move |value| last_action.set(Some(value)),
                            "New"
                        }
                        MenubarItem {
                            index: 1usize,
                            value: "open".to_string(),
                            disabled: true,
                            on_select: move |value| last_action.set(Some(value)),
                            "Open"
                        }
                        MenubarItem {
                            index: 2usize,
                            value: "save".to_string(),
                            on_select: move |value| last_action.set(Some(value)),
                            "Save"
                        }
                    }
                }
                MenubarMenu { index: 1usize,
                    MenubarTrigger { "Edit" }
                    MenubarContent {
                        MenubarItem {
                            index: 0usize,
                            value: "cut".to_string(),
                            on_select: move |value| last_action.set(Some(value)),
                            "Cut"
                        }
                        MenubarItem {
                            index: 1usize,
                            value: "copy".to_string(),
                            on_select: move |value| last_action.set(Some(value)),
                            "Copy"
                        }
                        MenubarItem {
                            index: 2usize,
                            value: "paste".to_string(),
                            on_select: move |value| last_action.set(Some(value)),
                            "Paste"
                        }
                    }
                }
            }
            span { class: "text-xs text-foreground-subtle",
                if let Some(action) = last_action() {
                    "Triggered command: {action}"
                } else {
                    "Click File or Edit, or navigate menus with Arrow keys."
                }
            }
        }
    }
}
