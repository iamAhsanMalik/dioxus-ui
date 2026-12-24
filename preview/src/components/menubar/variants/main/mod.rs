use dioxus::prelude::*;
use dioxus_components::Menubar;

#[component]
pub fn Demo() -> Element {
    let mut last_action = use_signal(|| None::<String>);

    rsx! {
        div { class: "flex w-full max-w-md flex-col items-center gap-4",
            Menubar::Root {
                Menubar::Menu { index: 0usize,
                    Menubar::Trigger { "File" }
                    Menubar::Content {
                        Menubar::Item {
                            index: 0usize,
                            value: "new".to_string(),
                            on_select: move |value| last_action.set(Some(value)),
                            "New"
                        }
                        Menubar::Item {
                            index: 1usize,
                            value: "open".to_string(),
                            disabled: true,
                            on_select: move |value| last_action.set(Some(value)),
                            "Open"
                        }
                        Menubar::Item {
                            index: 2usize,
                            value: "save".to_string(),
                            on_select: move |value| last_action.set(Some(value)),
                            "Save"
                        }
                    }
                }
                Menubar::Menu { index: 1usize,
                    Menubar::Trigger { "Edit" }
                    Menubar::Content {
                        Menubar::Item {
                            index: 0usize,
                            value: "cut".to_string(),
                            on_select: move |value| last_action.set(Some(value)),
                            "Cut"
                        }
                        Menubar::Item {
                            index: 1usize,
                            value: "copy".to_string(),
                            on_select: move |value| last_action.set(Some(value)),
                            "Copy"
                        }
                        Menubar::Item {
                            index: 2usize,
                            value: "paste".to_string(),
                            on_select: move |value| last_action.set(Some(value)),
                            "Paste"
                        }
                    }
                }
            }
            div { class: "flex min-h-6 items-center",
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
}
