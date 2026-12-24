use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::Popover;

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);
    let mut confirmed = use_signal(|| false);

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            Popover::Root { open: open(), on_open_change: move |v| open.set(v),
                Popover::Trigger { "Show Popover" }
                Popover::Content { gap: "0.75rem",
                    div { class: "flex w-60 flex-col gap-1.5 text-left",
                        h3 { class: "m-0 text-sm font-semibold text-foreground", "Delete Item?" }
                        p { class: "m-0 text-xs leading-relaxed text-foreground-subtle",
                            "This removes the selected draft from your workspace immediately."
                        }
                    }
                    div { class: "flex w-full items-center justify-end gap-2",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Destructive,
                            onclick: move |_| {
                                open.set(false);
                                confirmed.set(true);
                            },
                            "Confirm"
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            onclick: move |_| {
                                open.set(false);
                            },
                            "Cancel"
                        }
                    }
                }
            }
            div { class: "flex min-h-7 items-center justify-center",
                if confirmed() {
                    p { class: "m-0 rounded-md border border-border bg-surface-subtle px-3 py-1 text-xs font-semibold text-danger",
                        "Item deleted!"
                    }
                } else {
                    p { class: "m-0 text-xs text-foreground-subtle",
                        "Click Show Popover to open contextual actions."
                    }
                }
            }
        }
    }
}
