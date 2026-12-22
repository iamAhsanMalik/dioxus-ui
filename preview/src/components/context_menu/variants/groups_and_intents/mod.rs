use dioxus::prelude::*;
use dioxus_components::context_menu::*;

#[component]
pub fn Demo() -> Element {
    let mut locked = use_signal(|| false);
    let mut last = use_signal(|| "Right-click the card".to_string());

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.65rem; align-items: center;",
            ContextMenu {
                ContextMenuTrigger {
                    div { style: "padding: 1.5rem 2.5rem; border: 1px dashed var(--primary-color-6); border-radius: 0.5rem; font-size: 0.88rem;",
                        "Right-click for grouped block actions"
                    }
                }
                ContextMenuContent {
                    ContextMenuGroup {
                        ContextMenuLabel { "Block Controls" }
                        ContextMenuItem {
                            value: "duplicate".to_string(),
                            index: 0usize,
                            shortcut: Some("⌘D".to_string()),
                            on_select: move |v| last.set(v),
                            "Duplicate Block"
                        }
                        ContextMenuCheckboxItem {
                            checked: locked(),
                            shortcut: Some("⌘L".to_string()),
                            on_checked_change: move |v| locked.set(v),
                            "Lock Position"
                        }
                    }
                    ContextMenuSeparator {}
                    ContextMenuItem {
                        value: "reset".to_string(),
                        index: 1usize,
                        intent: ContextMenuItemIntent::Warning,
                        on_select: move |v| last.set(v),
                        "Reset Block Props"
                    }
                    ContextMenuItem {
                        value: "remove".to_string(),
                        index: 2usize,
                        intent: ContextMenuItemIntent::Destructive,
                        shortcut: Some("⌫".to_string()),
                        on_select: move |v| last.set(v),
                        "Remove Block"
                    }
                }
            }
            span { style: "font-size: 0.8rem; color: var(--secondary-color-5);", "Selected: {last} (Locked: {locked})" }
        }
    }
}
