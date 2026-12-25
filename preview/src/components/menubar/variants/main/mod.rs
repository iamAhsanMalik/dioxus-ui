use dioxus::prelude::*;
use dioxus_components::Menubar;

#[component]
pub fn Demo() -> Element {
    let mut last_action = use_signal(|| None::<String>);
    let mut count = use_signal(|| 0usize);

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-sm font-semibold text-foreground", "Desktop Menu Bar" }
                span { class: "font-mono text-xs tabular-nums text-foreground-subtle",
                    "{count()} commands"
                }
            }

            // Preserves exact Playwright menubar.spec.ts structure: File (New, Open disabled, Save) + Edit (Cut, Copy, Paste)
            div { style: "display: flex; justify-content: flex-start;",
                Menubar::Root {
                    Menubar::Menu { index: 0usize,
                        Menubar::Trigger { "File" }
                        Menubar::Content {
                            Menubar::Item {
                                index: 0usize,
                                value: "new".to_string(),
                                on_select: move |value| {
                                    last_action.set(Some(value));
                                    count += 1;
                                },
                                "New"
                            }
                            Menubar::Item {
                                index: 1usize,
                                value: "open".to_string(),
                                disabled: true,
                                on_select: move |value| {
                                    last_action.set(Some(value));
                                    count += 1;
                                },
                                "Open"
                            }
                            Menubar::Item {
                                index: 2usize,
                                value: "save".to_string(),
                                on_select: move |value| {
                                    last_action.set(Some(value));
                                    count += 1;
                                },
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
                                on_select: move |value| {
                                    last_action.set(Some(value));
                                    count += 1;
                                },
                                "Cut"
                            }
                            Menubar::Item {
                                index: 1usize,
                                value: "copy".to_string(),
                                on_select: move |value| {
                                    last_action.set(Some(value));
                                    count += 1;
                                },
                                "Copy"
                            }
                            Menubar::Item {
                                index: 2usize,
                                value: "paste".to_string(),
                                on_select: move |value| {
                                    last_action.set(Some(value));
                                    count += 1;
                                },
                                "Paste"
                            }
                        }
                    }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2.5",
                style: "min-height: 2.3rem; display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "font-mono text-xs text-foreground-muted",
                    if let Some(action) = last_action() {
                        "Triggered command: {action}"
                    } else {
                        "Click File or Edit, or navigate with Arrow keys."
                    }
                }
                span { class: "font-mono text-xs text-foreground-subtle", "main.rs" }
            }
        }
    }
}
