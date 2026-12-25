use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::Dialog;
use dioxus_components::dialog::Styles;

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-6 text-center",
            span { class: "inline-flex items-center gap-1.5 rounded-full border border-border bg-surface px-2.5 py-0.5 text-xs font-medium text-foreground-muted",
                "v0.8.0-alpha.4 · Production"
            }
            p { class: "max-w-sm text-sm text-foreground-subtle m-0",
                "Inspect build artifacts, bundle size, and deployment metadata in an accessible modal dialog."
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                onclick: move |_| open.set(true),
                "Show Dialog"
            }
        }
        Dialog::Root { open: open(), on_open_change: move |v| open.set(v),
            div { class: Styles::dx_dialog_window_controls,
                button {
                    class: Styles::dx_dialog_close,
                    r#type: "button",
                    aria_label: "Close",
                    tabindex: if open() { "0" } else { "-1" },
                    onclick: move |_| open.set(false),
                    "×"
                }
            }
            div { class: "flex flex-col gap-4 text-left",
                div { class: "flex items-center gap-2",
                    span { class: "inline-block h-2 w-2 rounded-full bg-[var(--secondary-success-color)]" }
                    span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                        "Deployment Verified"
                    }
                }
                div { class: "flex flex-col gap-1",
                    Dialog::Title { "Item information" }
                    Dialog::Description {
                        "Production WASM bundle compiled cleanly with zero eval calls and full WCAG 2.2 AA contrast."
                    }
                }
                div { class: "grid grid-cols-2 gap-3 rounded-lg border border-border bg-surface p-3 text-sm",
                    div { class: "flex flex-col gap-0.5",
                        span { class: "text-xs text-foreground-subtle", "Target" }
                        span { class: "font-medium text-foreground", "wasm32-unknown" }
                    }
                    div { class: "flex flex-col gap-0.5",
                        span { class: "text-xs text-foreground-subtle", "Components" }
                        span { class: "font-medium text-foreground", "81 primitives" }
                    }
                    div { class: "flex flex-col gap-0.5",
                        span { class: "text-xs text-foreground-subtle", "Focus Trap" }
                        span { class: "font-medium text-foreground", "Active (Modal)" }
                    }
                    div { class: "flex flex-col gap-0.5",
                        span { class: "text-xs text-foreground-subtle", "Dismiss" }
                        span { class: "font-medium text-foreground", "Esc / Outside" }
                    }
                }
            }
        }
    }
}
