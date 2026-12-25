use dioxus::prelude::*;
use dioxus_components::DropdownMenu;
use dioxus_components::dropdown_menu::Styles;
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

    let operations = Operation::iter().enumerate().map(|(i, o)| {
        rsx! {
            DropdownMenu::Item::<Operation> {
                class: Styles::dx_dropdown_menu_item,
                value: o,
                index: i,
                disabled: matches!(o, Operation::Undo),
                on_select: move |value| {
                    selected_operation.set(Some(value));
                },
                {o.to_string()}
            }
        }
    });

    rsx! {
        div { class: "flex flex-col items-center gap-4",
            DropdownMenu::Root { class: Styles::dx_dropdown_menu, default_open: false,
                DropdownMenu::Trigger { class: Styles::dx_dropdown_menu_trigger, "Open Menu" }
                DropdownMenu::Content { class: Styles::dx_dropdown_menu_content, {operations} }
            }
            div { class: "flex min-h-7 items-center justify-center",
                if let Some(op) = selected_operation() {
                    span { class: "rounded-full border border-border bg-surface px-3 py-0.5 text-xs font-medium text-foreground-muted",
                        "Selected: {op}"
                    }
                } else {
                    span { class: "text-xs text-foreground-subtle",
                        "Choose an action from the menu."
                    }
                }
            }
        }
    }
}
