use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::AlertDialog;

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);
    let mut confirmed = use_signal(|| false);
    let mut target = use_signal(|| "dioxus-prod-us");

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.2rem 0.5rem; border-radius: 0.45rem; border: 1px solid #ef4444; background: rgba(239,68,68,0.14); color: inherit; font-size: 0.7rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.2rem 0.5rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                span { class: "text-sm font-semibold text-foreground", "Danger Zone" }
                div { style: "display: inline-flex; gap: 0.25rem;",
                    for env in ["dioxus-prod-us", "staging-edge"] {
                        button {
                            r#type: "button",
                            style: pill_style(target() == env),
                            onclick: move |_| {
                                target.set(env);
                                confirmed.set(false);
                            },
                            "{env}"
                        }
                    }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle p-3.5",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; flex-wrap: wrap;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "font-mono text-xs font-semibold text-foreground", "{target()}" }
                    span { class: "text-xs text-foreground-subtle",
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

            div { style: "min-height: 2rem; display: flex; align-items: center;",
                if confirmed() {
                    div {
                        class: "w-full rounded-lg border border-border bg-surface-subtle px-3 py-1.5 text-xs font-medium text-danger",
                        style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                        span { "Item deleted! ({target()})" }
                        button {
                            r#type: "button",
                            class: "cursor-pointer border-none bg-transparent text-xs text-foreground-muted underline",
                            onclick: move |_| confirmed.set(false),
                            "Reset demo"
                        }
                    }
                } else {
                    span { class: "text-xs text-foreground-subtle",
                        "Requires explicit confirmation; focus starts safely on Cancel."
                    }
                }
            }
        }

        // Preserves exact Playwright alert-dialog.spec.ts focus cycle: Cancel -> Delete -> Cancel
        AlertDialog::Root { open: open(), on_open_change: move |v| open.set(v),
            AlertDialog::Title { "Delete item" }
            AlertDialog::Description {
                "Are you sure you want to delete \"{target()}\"? All associated preview deployments and logs will be permanently removed. This action cannot be undone."
            }
            AlertDialog::Actions {
                AlertDialog::Cancel { "Cancel" }
                AlertDialog::Action { on_click: move |_| confirmed.set(true), "Delete" }
            }
        }
    }
}
