use dioxus::prelude::*;
use dioxus_components::Kbd;

#[component]
pub fn Demo() -> Element {
    let mut mac_mode = use_signal(|| false);

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.2rem 0.55rem; border-radius: 9999px; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.2rem 0.55rem; border-radius: 9999px; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;"
        }
    };

    let mod_key = if mac_mode() { "⌘" } else { "Ctrl" };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Keyboard Shortcuts" }
                    span { class: "text-xs text-foreground-subtle",
                        "Semantic keycap hints for command menus and toolbars."
                    }
                }
                div { style: "display: inline-flex; gap: 0.25rem;",
                    button {
                        r#type: "button",
                        style: pill_style(!mac_mode()),
                        onclick: move |_| mac_mode.set(false),
                        "Win / Linux"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(mac_mode()),
                        onclick: move |_| mac_mode.set(true),
                        "macOS"
                    }
                }
            }

            // Primary row (preserves exact Playwright anchor: 3 kbd elements inside [data-kbd-group]: Ctrl, Shift, P)
            div {
                class: "rounded-lg border border-border bg-surface-subtle px-4 py-3",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 1rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-medium text-foreground", "Command Palette" }
                    span { class: "text-xs text-foreground-muted",
                        "Jump to components or theme actions"
                    }
                }
                Kbd::Group {
                    Kbd::Root { "{mod_key}" }
                    Kbd::Root { "Shift" }
                    Kbd::Root { "P" }
                }
            }

            // Secondary reference rows (styled spans so [data-kbd-group] > kbd count stays 3)
            div { style: "display: flex; flex-direction: column; gap: 0.45rem;",
                for (action, keys) in [
                    ("Quick Search", if mac_mode() { "⌘ + K" } else { "Ctrl + K" }),
                    ("Toggle Sidebar", if mac_mode() { "⌘ + B" } else { "Ctrl + B" }),
                ] {
                    div {
                        class: "rounded-lg border border-border bg-surface px-3 py-2",
                        style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                        span { class: "text-xs font-medium text-foreground-muted", "{action}" }
                        span {
                            class: "font-mono text-xs text-foreground",
                            style: "padding: 0.1rem 0.45rem; border-radius: 0.35rem; border: 1px solid var(--border, #334155);",
                            "{keys}"
                        }
                    }
                }
            }
        }
    }
}
