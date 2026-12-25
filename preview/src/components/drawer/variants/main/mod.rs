use dioxus::prelude::*;
use dioxus_components::drawer::DrawerSide;
use dioxus_components::Drawer;

#[component]
pub fn Demo() -> Element {
    let mut side = use_signal(|| DrawerSide::Right);
    let mut alerts = use_signal(|| true);
    let mut reduced_motion = use_signal(|| false);
    let mut shortcuts = use_signal(|| true);

    let active_count = [alerts(), reduced_motion(), shortcuts()]
        .into_iter()
        .filter(|&v| v)
        .count();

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
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Preferences Drawer" }
                    span { class: "text-xs text-foreground-subtle",
                        "{active_count}/3 workspace options enabled."
                    }
                }
                div { style: "display: inline-flex; gap: 0.25rem;",
                    for (label, opt) in [
                        ("Right", DrawerSide::Right),
                        ("Left", DrawerSide::Left),
                        ("Bottom", DrawerSide::Bottom),
                    ] {
                        button {
                            r#type: "button",
                            style: pill_style(side() == opt),
                            onclick: move |_| side.set(opt),
                            "{label}"
                        }
                    }
                }
            }

            // Preserves Playwright drawer.spec.ts: default Right side, "Open Drawer", "Workspace Settings", "Close Drawer", backdrop click
            Drawer::Root {
                side: side(),
                Drawer::Trigger { class: "inline-flex w-full items-center justify-center gap-2 rounded-lg border border-border bg-surface-subtle px-4 py-2 text-sm font-medium text-foreground transition-colors hover:bg-surface-hover",
                    "Open Drawer"
                }
                Drawer::Backdrop {}
                Drawer::Content {
                    Drawer::Handle {}
                    div { class: "flex flex-col gap-1",
                        Drawer::Title { "Workspace Settings" }
                        Drawer::Description { "Toggle notifications and display preferences live." }
                    }
                    div { class: "my-2 flex flex-col gap-2.5",
                        button {
                            r#type: "button",
                            class: "flex w-full cursor-pointer items-center justify-between rounded-lg border border-border bg-surface p-3 text-left transition-colors hover:bg-surface-subtle",
                            onclick: move |_| alerts.toggle(),
                            div { class: "flex flex-col gap-0.5",
                                span { class: "text-sm font-medium text-foreground", "Release alerts" }
                                span { class: "text-xs text-foreground-subtle", "Notify on CI and Pages deploys" }
                            }
                            span {
                                style: pill_style(alerts()),
                                if alerts() { "Enabled" } else { "Off" }
                            }
                        }
                        button {
                            r#type: "button",
                            class: "flex w-full cursor-pointer items-center justify-between rounded-lg border border-border bg-surface p-3 text-left transition-colors hover:bg-surface-subtle",
                            onclick: move |_| reduced_motion.toggle(),
                            div { class: "flex flex-col gap-0.5",
                                span { class: "text-sm font-medium text-foreground", "Reduced motion" }
                                span { class: "text-xs text-foreground-subtle", "Follow system animation preference" }
                            }
                            span {
                                style: pill_style(reduced_motion()),
                                if reduced_motion() { "On" } else { "Auto" }
                            }
                        }
                        button {
                            r#type: "button",
                            class: "flex w-full cursor-pointer items-center justify-between rounded-lg border border-border bg-surface p-3 text-left transition-colors hover:bg-surface-subtle",
                            onclick: move |_| shortcuts.toggle(),
                            div { class: "flex flex-col gap-0.5",
                                span { class: "text-sm font-medium text-foreground", "Keyboard shortcuts" }
                                span { class: "text-xs text-foreground-subtle", "Press ⌘K anywhere to search" }
                            }
                            span {
                                style: pill_style(shortcuts()),
                                if shortcuts() { "Active" } else { "Off" }
                            }
                        }
                    }
                    Drawer::Close { "Close Drawer" }
                }
            }
        }
    }
}
