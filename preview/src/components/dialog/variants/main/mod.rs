use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::dialog::Styles;
use dioxus_components::Dialog;

#[component]
pub fn Demo() -> Element {
    let mut open = use_signal(|| false);
    let mut env = use_signal(|| "Production");

    let (release_tag, target, bundle_size, build_sha) = match env() {
        "Staging" => ("v0.8.3-rc.1 · Staging", "wasm32-unknown", "284 KB gzip", "8a2f19c"),
        "Preview" => ("pr-85 · Preview", "wasm32-unknown", "291 KB gzip", "9d34c79"),
        _ => ("v0.8.2 · Production", "wasm32-unknown", "278 KB gzip", "0d2541b"),
    };

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                span { class: "inline-flex items-center gap-1.5 rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-xs font-medium text-foreground-muted",
                    "{release_tag}"
                }
                div { style: "display: inline-flex; gap: 0.25rem;",
                    for opt in ["Production", "Staging", "Preview"] {
                        button {
                            r#type: "button",
                            style: pill_style(env() == opt),
                            onclick: move |_| env.set(opt),
                            "{opt}"
                        }
                    }
                }
            }

            p { class: "m-0 text-xs leading-relaxed text-foreground-subtle",
                "Inspect build artifacts, bundle size, and deployment metadata in an accessible modal dialog with focus trapping."
            }

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "font-mono text-xs text-foreground-muted", "SHA {build_sha} · {bundle_size}" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    onclick: move |_| open.set(true),
                    "Show Dialog"
                }
            }
        }

        // Preserves exact Playwright dialog.spec.ts focus trap: ONLY the single close button inside Dialog::Root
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
                        "{env} Deployment Verified"
                    }
                }
                div { class: "flex flex-col gap-1",
                    Dialog::Title { "Item information" }
                    Dialog::Description {
                        "WASM bundle ({release_tag}) compiled cleanly with zero eval calls and full WCAG 2.2 AA contrast."
                    }
                }
                div {
                    class: "rounded-lg border border-border bg-surface p-3 text-sm",
                    style: "display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 0.75rem;",
                    div { class: "flex flex-col gap-0.5",
                        span { class: "text-xs text-foreground-subtle", "Target" }
                        span { class: "font-mono text-xs font-medium text-foreground", "{target}" }
                    }
                    div { class: "flex flex-col gap-0.5",
                        span { class: "text-xs text-foreground-subtle", "Bundle Size" }
                        span { class: "font-mono text-xs font-medium text-foreground", "{bundle_size}" }
                    }
                    div { class: "flex flex-col gap-0.5",
                        span { class: "text-xs text-foreground-subtle", "Commit SHA" }
                        span { class: "font-mono text-xs font-medium text-foreground", "{build_sha}" }
                    }
                    div { class: "flex flex-col gap-0.5",
                        span { class: "text-xs text-foreground-subtle", "Dismiss" }
                        span { class: "font-medium text-foreground text-xs", "Esc / Outside" }
                    }
                }
            }
        }
    }
}
