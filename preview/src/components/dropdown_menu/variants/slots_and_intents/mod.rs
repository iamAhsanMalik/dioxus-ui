use dioxus::prelude::*;
use dioxus_components::dropdown_menu::*;

#[component]
pub fn Demo() -> Element {
    let mut show_grid = use_signal(|| true);
    let mut density = use_signal(|| "comfortable");
    let mut last = use_signal(|| "None".to_string());

    rsx! {
        div { style: "display: flex; align-items: center; gap: 1rem;",
            DropdownMenu {
                DropdownMenuTrigger { "Workspace Menu" }
                DropdownMenuContent {
                    DropdownMenuHeader { "ahsan.selfima.com" }
                    DropdownMenuGroup {
                        DropdownMenuLabel { "Actions" }
                        DropdownMenuItem {
                            value: "publish".to_string(),
                            index: 0usize,
                            intent: MenuItemIntent::Success,
                            shortcut: Some("⌘P".to_string()),
                            description: Some("Compile Zero-JS bundle to Edge".to_string()),
                            on_select: move |v| last.set(v),
                            "Publish Site"
                        }
                        DropdownMenuItem {
                            value: "reset".to_string(),
                            index: 1usize,
                            intent: MenuItemIntent::Warning,
                            shortcut: Some("⌘R".to_string()),
                            on_select: move |v| last.set(v),
                            "Reset Layout"
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuGroup {
                        DropdownMenuLabel { "Canvas" }
                        DropdownMenuCheckboxItem {
                            checked: show_grid(),
                            shortcut: Some("G".to_string()),
                            on_checked_change: move |v| show_grid.set(v),
                            "Show Dot Grid"
                        }
                        DropdownMenuRadioItem {
                            selected: density() == "comfortable",
                            on_select: move |_| density.set("comfortable"),
                            "Comfortable Density"
                        }
                        DropdownMenuRadioItem {
                            selected: density() == "compact",
                            on_select: move |_| density.set("compact"),
                            "Compact Density"
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem {
                        value: "delete".to_string(),
                        index: 2usize,
                        intent: MenuItemIntent::Destructive,
                        shortcut: Some("⌫".to_string()),
                        on_select: move |v| last.set(v),
                        "Delete Page"
                    }
                    DropdownMenuFooter { "Density: {density} · Grid: {show_grid}" }
                }
            }
            span { style: "font-size: 0.82rem; color: var(--secondary-color-5);", "Last action: {last}" }
        }
    }
}
