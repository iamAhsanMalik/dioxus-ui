use dioxus::prelude::*;
use dioxus_components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger, Styles,
};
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
            DropdownMenuItem::<Operation> {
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
        div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-6",
            DropdownMenu { class: Styles::dx_dropdown_menu, default_open: false,
                DropdownMenuTrigger { class: Styles::dx_dropdown_menu_trigger, "Open Menu" }
                DropdownMenuContent { class: Styles::dx_dropdown_menu_content, {operations} }
            }
            if let Some(op) = selected_operation() {
                span { class: "rounded-full border border-border bg-surface px-3 py-1 text-xs font-medium text-foreground-muted",
                    "Selected: {op}"
                }
            }
        }
    }
}
