use dioxus::prelude::*;
use dioxus_components::Menubar;

#[component]
pub fn Demo() -> Element {
    let mut last_command = use_signal(|| None::<String>);
    let mut roving_loop = use_signal(|| true);
    let mut menubar_disabled = use_signal(|| false);

    rsx! {
        div {
            id: "w3-menubar-container",
            class: "flex w-full max-w-lg flex-col justify-between gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            style: "min-height: 260px;",

            div { class: "flex flex-wrap items-center justify-between gap-2",
                span { class: "text-sm font-semibold text-foreground", "Editor Menubar" }
                div { class: "flex gap-2",
                    button {
                        id: "w3-menubar-toggle-loop",
                        r#type: "button",
                        aria_pressed: if roving_loop() { "true" } else { "false" },
                        class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        onclick: move |_| roving_loop.toggle(),
                        if roving_loop() { "Loop: On" } else { "Loop: Off" }
                    }
                    button {
                        id: "w3-menubar-toggle-disabled",
                        r#type: "button",
                        aria_pressed: if menubar_disabled() { "true" } else { "false" },
                        class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                        onclick: move |_| menubar_disabled.toggle(),
                        if menubar_disabled() { "Enable Bar" } else { "Disable Bar" }
                    }
                }
            }

            Menubar::Root {
                roving_loop: roving_loop(),
                disabled: menubar_disabled(),
                Menubar::Menu { index: 0usize,
                    Menubar::Trigger { "File" }
                    Menubar::Content {
                        id: "w3-menubar-file-menu".to_string(),
                        Menubar::Item {
                            index: 0usize,
                            value: "file:new".to_string(),
                            on_select: move |v| last_command.set(Some(v)),
                            div { class: "flex w-full items-center justify-between gap-4",
                                span { "New File" }
                                span { class: "text-xs text-foreground-subtle", "Ctrl+N" }
                            }
                        }
                        Menubar::Item {
                            index: 1usize,
                            value: "file:save".to_string(),
                            on_select: move |v| last_command.set(Some(v)),
                            div { class: "flex w-full items-center justify-between gap-4",
                                span { "Save" }
                                span { class: "text-xs text-foreground-subtle", "Ctrl+S" }
                            }
                        }
                        Menubar::Item {
                            index: 2usize,
                            value: "file:export-pdf".to_string(),
                            disabled: true,
                            on_select: move |v| last_command.set(Some(v)),
                            div { class: "flex w-full items-center justify-between gap-4",
                                span { "Export PDF" }
                                span { class: "text-xs text-foreground-subtle", "Ctrl+E" }
                            }
                        }
                    }
                }
                Menubar::Menu { index: 1usize,
                    Menubar::Trigger { "Edit" }
                    Menubar::Content {
                        id: "w3-menubar-edit-menu".to_string(),
                        Menubar::Item {
                            index: 0usize,
                            value: "edit:undo".to_string(),
                            on_select: move |v| last_command.set(Some(v)),
                            div { class: "flex w-full items-center justify-between gap-4",
                                span { "Undo" }
                                span { class: "text-xs text-foreground-subtle", "Ctrl+Z" }
                            }
                        }
                        Menubar::Item {
                            index: 1usize,
                            value: "edit:find".to_string(),
                            on_select: move |v| last_command.set(Some(v)),
                            div { class: "flex w-full items-center justify-between gap-4",
                                span { "Find" }
                                span { class: "text-xs text-foreground-subtle", "Ctrl+F" }
                            }
                        }
                        Menubar::Item {
                            index: 2usize,
                            value: "edit:replace".to_string(),
                            on_select: move |v| last_command.set(Some(v)),
                            div { class: "flex w-full items-center justify-between gap-4",
                                span { "Replace" }
                                span { class: "text-xs text-foreground-subtle", "Ctrl+H" }
                            }
                        }
                    }
                }
                Menubar::Menu { index: 2usize,
                    Menubar::Trigger { "View" }
                    Menubar::Content {
                        id: "w3-menubar-view-menu".to_string(),
                        Menubar::Item {
                            index: 0usize,
                            value: "view:zoom-in".to_string(),
                            on_select: move |v| last_command.set(Some(v)),
                            div { class: "flex w-full items-center justify-between gap-4",
                                span { "Zoom In" }
                                span { class: "text-xs text-foreground-subtle", "Ctrl++" }
                            }
                        }
                        Menubar::Item {
                            index: 1usize,
                            value: "view:fullscreen".to_string(),
                            on_select: move |v| last_command.set(Some(v)),
                            div { class: "flex w-full items-center justify-between gap-4",
                                span { "Fullscreen" }
                                span { class: "text-xs text-foreground-subtle", "F11" }
                            }
                        }
                    }
                }
            }

            p {
                id: "w3-menubar-status",
                role: "status",
                class: "m-0 rounded-lg border border-border bg-surface px-3 py-2 text-xs text-foreground-muted",
                if let Some(cmd) = last_command() {
                    "Last command: {cmd}"
                } else {
                    "Open a menu with click or Arrow keys to trigger commands."
                }
            }
        }
    }
}
