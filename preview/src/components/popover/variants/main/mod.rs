use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::Popover;

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);
    let mut confirmed = use_signal(|| false);

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 26rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Draft · release-v0.8.md" }
                    span { class: "text-xs text-foreground-subtle", "Last edited 4 minutes ago" }
                }
                span {
                    style: if confirmed() {
                        "padding: 0.15rem 0.5rem; border-radius: 9999px; background: rgba(239,68,68,0.16); color: #ef4444; font-size: 0.68rem; font-weight: 600;"
                    } else {
                        "padding: 0.15rem 0.5rem; border-radius: 9999px; border: 1px solid var(--border, #334155); font-size: 0.68rem; font-weight: 500;"
                    },
                    if confirmed() { "Deleted" } else { "Active" }
                }
            }

            // Preserves exact Playwright popover.spec.ts focus trap: ONLY Confirm + Cancel inside Popover::Content
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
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

                if confirmed() {
                    button {
                        r#type: "button",
                        class: "cursor-pointer rounded-md border border-border bg-transparent px-2.5 py-1 text-xs text-foreground-muted hover:text-foreground",
                        onclick: move |_| confirmed.set(false),
                        "Restore"
                    }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "min-height: 2.2rem; display: flex; align-items: center;",
                if confirmed() {
                    p { class: "m-0 text-xs font-semibold text-danger", "Item deleted!" }
                } else {
                    p { class: "m-0 text-xs text-foreground-subtle",
                        "Click Show Popover to open contextual confirmation."
                    }
                }
            }
        }
    }
}
