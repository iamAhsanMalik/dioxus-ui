use dioxus::prelude::*;
use dioxus_components::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogActions, AlertDialogCancel, AlertDialogDescription,
    AlertDialogTitle,
};
use dioxus_components::button::{Button, ButtonVariant};

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);
    let mut confirmed = use_signal(|| false);

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex items-start justify-between gap-4",
                div { class: "flex flex-col gap-1",
                    h4 { class: "m-0 text-sm font-semibold text-foreground", "Danger Zone" }
                    p { class: "m-0 text-xs text-foreground-subtle",
                        "Permanently remove this deployment and revoke its preview URL."
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Destructive,
                    onclick: move |_| open.set(true),
                    "Show Alert Dialog"
                }
            }
            if confirmed() {
                div { class: "flex items-center justify-between rounded-lg border border-border bg-surface px-3 py-2 text-xs font-medium text-danger",
                    span { "Item deleted!" }
                    button {
                        r#type: "button",
                        class: "cursor-pointer border-none bg-transparent text-xs text-foreground-muted underline",
                        onclick: move |_| confirmed.set(false),
                        "Reset demo"
                    }
                }
            }
        }
        AlertDialog { open: open(), on_open_change: move |v| open.set(v),
            AlertDialogTitle { "Delete item" }
            AlertDialogDescription {
                "Are you sure you want to delete this item? All associated preview deployments and logs will be permanently removed. This action cannot be undone."
            }
            AlertDialogActions {
                AlertDialogCancel { "Cancel" }
                AlertDialogAction { on_click: move |_| confirmed.set(true), "Delete" }
            }
        }
    }
}
