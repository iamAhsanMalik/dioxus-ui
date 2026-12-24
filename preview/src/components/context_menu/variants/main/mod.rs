use dioxus::prelude::*;
use dioxus_components::ContextMenu;

#[component]
pub fn Demo() -> Element {
    let mut selected_item = use_signal(|| None::<String>);

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            ContextMenu::Root {
                ContextMenu::Trigger { class: "flex h-36 w-72 flex-col items-center justify-center gap-1.5 rounded-xl border border-dashed border-border-strong bg-surface-subtle text-sm font-medium text-foreground transition-colors hover:bg-surface-elevated",
                    span { "right click here" }
                    span { class: "text-xs font-normal text-foreground-subtle",
                        "or long-press on touch devices"
                    }
                }
                ContextMenu::Content {
                    ContextMenu::Item {
                        value: "Edit".to_string(),
                        index: 0usize,
                        on_select: move |value| {
                            selected_item.set(Some(value));
                        },
                        div { class: "flex w-full items-center justify-between gap-6",
                            span { "Edit" }
                            span { class: "text-xs text-foreground-subtle", "⌘E" }
                        }
                    }
                    ContextMenu::Item {
                        value: "Undo".to_string(),
                        index: 1usize,
                        disabled: true,
                        on_select: move |value| {
                            selected_item.set(Some(value));
                        },
                        div { class: "flex w-full items-center justify-between gap-6",
                            span { "Undo" }
                            span { class: "text-xs text-foreground-subtle", "⌘Z" }
                        }
                    }
                    ContextMenu::Item {
                        value: "Duplicate".to_string(),
                        index: 2usize,
                        on_select: move |value| {
                            selected_item.set(Some(value));
                        },
                        div { class: "flex w-full items-center justify-between gap-6",
                            span { "Duplicate" }
                            span { class: "text-xs text-foreground-subtle", "⌘D" }
                        }
                    }
                    ContextMenu::Item {
                        value: "Delete".to_string(),
                        index: 3usize,
                        on_select: move |value| {
                            selected_item.set(Some(value));
                        },
                        div { class: "flex w-full items-center justify-between gap-6 text-danger",
                            span { "Delete" }
                            span { class: "text-xs opacity-75", "⌫" }
                        }
                    }
                }
            }
            div { class: "flex min-h-7 items-center justify-center",
                if let Some(item) = selected_item() {
                    span { class: "rounded-full border border-border bg-surface px-3 py-0.5 text-xs font-medium text-foreground-muted",
                        "Selected: {item}"
                    }
                } else {
                    span { class: "text-xs text-foreground-subtle",
                        "Right-click the target area to open actions."
                    }
                }
            }
        }
    }
}
