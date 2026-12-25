use dioxus::prelude::*;
use dioxus_components::dropdown_menu::Styles;
use dioxus_components::DropdownMenu;
use strum::IntoEnumIterator;

#[derive(Clone, Copy, strum::Display, strum::EnumIter, PartialEq)]
enum Operation {
    Edit,
    Undo,
    Duplicate,
    Delete,
}

#[component]
pub fn Demo() -> Element {
    let mut selected_operation = use_signal(|| None::<Operation>);
    let mut action_count = use_signal(|| 0usize);

    let operations = Operation::iter().enumerate().map(|(i, o)| {
        rsx! {
            DropdownMenu::Item::<Operation> {
                class: Styles::dx_dropdown_menu_item,
                value: o,
                index: i,
                disabled: matches!(o, Operation::Undo),
                on_select: move |value| {
                    selected_operation.set(Some(value));
                    action_count += 1;
                },
                {o.to_string()}
            }
        }
    });

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 26rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Document Actions" }
                    span { class: "text-xs text-foreground-subtle",
                        "ArrowDown / Enter to run · Undo is disabled."
                    }
                }

                // Preserves exact Playwright dropdown-menu.spec.ts trigger + items
                DropdownMenu::Root { class: Styles::dx_dropdown_menu, default_open: false,
                    DropdownMenu::Trigger { class: Styles::dx_dropdown_menu_trigger, "Open Menu" }
                    DropdownMenu::Content { class: Styles::dx_dropdown_menu_content, {operations} }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "min-height: 2.3rem; display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                if let Some(op) = selected_operation() {
                    span { class: "text-xs font-medium text-foreground", "Selected: {op}" }
                } else {
                    span { class: "text-xs text-foreground-subtle",
                        "Choose an action from the menu."
                    }
                }
                span { class: "font-mono text-xs tabular-nums text-foreground-muted",
                    "{action_count()} runs"
                }
            }
        }
    }
}
