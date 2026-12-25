use dioxus::prelude::*;
use dioxus_components::AlertDialog;
use dioxus_components::button::{Button, ButtonVariant};

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);
    let mut confirmed = use_signal(|| false);

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-3",
            div { class: "flex items-center justify-between gap-4 rounded-xl border border-border bg-surface p-4",
                div { class: "flex flex-col gap-0.5",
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
            div { class: "flex min-h-8 items-center",
                if confirmed() {
                    div { class: "flex w-full items-center justify-between rounded-lg border border-border bg-surface-subtle px-3 py-1.5 text-xs font-medium text-danger",
                        span { "Item deleted!" }
                        button {
                            r#type: "button",
                            class: "cursor-pointer border-none bg-transparent text-xs text-foreground-muted underline",
                            onclick: move |_| confirmed.set(false),
                            "Reset demo"
                        }
                    }
                } else {
                    span { class: "text-xs text-foreground-subtle",
                        "Requires explicit confirmation before executing destructive actions."
                    }
                }
            }
        }
        AlertDialog::Root { open: open(), on_open_change: move |v| open.set(v),
            AlertDialog::Title { "Delete item" }
            AlertDialog::Description {
                "Are you sure you want to delete this item? All associated preview deployments and logs will be permanently removed. This action cannot be undone."
            }
            AlertDialog::Actions {
                AlertDialog::Cancel { "Cancel" }
                AlertDialog::Action { on_click: move |_| confirmed.set(true), "Delete" }
            }
        }
    }
}
