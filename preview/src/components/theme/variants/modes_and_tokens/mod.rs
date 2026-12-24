use dioxus::prelude::*;
use dioxus_components::theme::{use_theme, ThemeMode, ThemeProvider, ThemeToggle};

fn mode_label(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::System => "System",
        ThemeMode::Light => "Light",
        ThemeMode::Dark => "Dark",
    }
}

#[component]
fn TokenPreviewPanel(event_log: Signal<String>, changes: Signal<usize>) -> Element {
    let theme = use_theme();
    let active = (theme.mode)();

    let swatches = [
        (
            "Surface",
            "var(--primary-color-1)",
            "var(--secondary-color-4)",
        ),
        (
            "Subtle",
            "var(--primary-color-2)",
            "var(--secondary-color-4)",
        ),
        (
            "Elevated",
            "var(--primary-color-3)",
            "var(--secondary-color-4)",
        ),
        (
            "Border",
            "var(--primary-color-6)",
            "var(--secondary-color-4)",
        ),
        ("Accent", "var(--dx-accent)", "#ffffff"),
    ];

    rsx! {
        div {
            style: "display: flex; flex-direction: column; gap: 1rem; padding: 1.25rem; border-radius: 0.75rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-1); color: var(--secondary-color-4);",
            div {
                style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div {
                    div { style: "font-size: 0.875rem; font-weight: 600;", "Controlled Theme Scope" }
                    div { style: "font-size: 0.75rem; opacity: 0.75;",
                        "sync_document: false · active mode: {mode_label(active)}"
                    }
                }
                div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;",
                    ThemeToggle { cycle_system: false, "Toggle Light/Dark" }
                    ThemeToggle { cycle_system: true, "Cycle All" }
                }
            }

            div {
                style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;",
                for target in [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark] {
                    button {
                        r#type: "button",
                        style: if active == target {
                            "padding: 0.375rem 0.75rem; border-radius: 0.5rem; border: 1px solid var(--dx-accent); background: var(--dx-accent); color: #ffffff; font-size: 0.75rem; font-weight: 600; cursor: pointer;"
                        } else {
                            "padding: 0.375rem 0.75rem; border-radius: 0.5rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-2); color: var(--secondary-color-4); font-size: 0.75rem; font-weight: 500; cursor: pointer;"
                        },
                        onclick: move |_| theme.set_mode.call(target),
                        "{mode_label(target)}"
                    }
                }
                button {
                    r#type: "button",
                    style: "padding: 0.375rem 0.75rem; border-radius: 0.5rem; border: 1px solid var(--primary-color-6); background: transparent; color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;",
                    onclick: move |_| theme.toggle_light_dark(),
                    "use_theme().toggle_light_dark()"
                }
            }

            div {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(110px, 1fr)); gap: 0.625rem;",
                for (name, bg, fg) in swatches {
                    div {
                        style: "border-radius: 0.5rem; border: 1px solid var(--primary-color-6); overflow: hidden;",
                        div {
                            style: "height: 2.5rem; background: {bg}; color: {fg}; display: flex; align-items: center; justify-content: center; font-size: 0.7rem; font-weight: 600;",
                            "{name}"
                        }
                        div {
                            style: "padding: 0.375rem 0.5rem; font-family: monospace; font-size: 0.65rem; background: var(--primary-color-1); color: var(--secondary-color-4); opacity: 0.85;",
                            "{bg}"
                        }
                    }
                }
            }

            div {
                style: "display: flex; flex-wrap: wrap; justify-content: space-between; gap: 0.5rem; padding-top: 0.75rem; border-top: 1px solid var(--primary-color-6); font-size: 0.75rem;",
                span { style: "opacity: 0.8;", "on_mode_change ({changes()} updates)" }
                span { style: "font-family: monospace; font-weight: 600;", "{event_log()}" }
            }
        }
    }
}

#[component]
pub fn Demo() -> Element {
    let mut controlled_mode = use_signal(|| Some(ThemeMode::Light));
    let mut event_log = use_signal(|| "Initial: Light".to_string());
    let mut changes = use_signal(|| 0usize);

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-4 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Theme Modes & Tokens" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Controlled and uncontrolled ThemeProvider scopes, ThemeToggle cycling, and live CSS tokens."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-xs text-foreground-muted",
                    "3 modes"
                }
            }

            ThemeProvider {
                mode: controlled_mode,
                sync_document: false,
                on_mode_change: move |next: ThemeMode| {
                    controlled_mode.set(Some(next));
                    changes += 1;
                    event_log.set(format!("Changed → {}", mode_label(next)));
                },
                TokenPreviewPanel { event_log, changes }
            }

            div {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
                ThemeProvider {
                    default_mode: ThemeMode::Light,
                    sync_document: false,
                    div {
                        style: "padding: 0.875rem; border-radius: 0.625rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-1); color: var(--secondary-color-4); display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                        div {
                            div { style: "font-size: 0.75rem; font-weight: 600;", "Uncontrolled Light" }
                            div { style: "font-size: 0.7rem; opacity: 0.75;", "default_mode: Light" }
                        }
                        ThemeToggle { "Toggle" }
                    }
                }
                ThemeProvider {
                    default_mode: ThemeMode::Dark,
                    sync_document: false,
                    div {
                        style: "padding: 0.875rem; border-radius: 0.625rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-1); color: var(--secondary-color-4); display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                        div {
                            div { style: "font-size: 0.75rem; font-weight: 600;", "Uncontrolled Dark" }
                            div { style: "font-size: 0.7rem; opacity: 0.75;", "default_mode: Dark" }
                        }
                        ThemeToggle { cycle_system: true, "Cycle" }
                    }
                }
            }
        }
    }
}
