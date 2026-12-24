use dioxus::prelude::*;
use dioxus_components::collapsible::{
    Collapsible, CollapsibleContent, CollapsibleItem, CollapsibleList, CollapsibleTrigger,
};

#[component]
pub fn Demo() -> Element {
    let mut controlled_open = use_signal(|| true);
    let mut nested_outer = use_signal(|| true);
    let mut nested_inner = use_signal(|| false);
    let mut change_count = use_signal(|| 0usize);
    let mut keep_mounted_clicks = use_signal(|| 0usize);

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-5 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Controlled, Keep-Mounted & Nested" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "External state control, default_open, disabled, keep_mounted DOM persistence, and nested panels."
                    }
                }
                span { class: "rounded-full border border-border bg-surface-subtle px-2.5 py-0.5 font-mono text-xs text-foreground-muted",
                    "{change_count()} events"
                }
            }

            div { class: "flex flex-col gap-3 rounded-lg border border-border bg-surface-subtle p-4",
                div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                    span { class: "text-xs font-semibold text-foreground",
                        "Controlled (open: {controlled_open()})"
                    }
                    div { style: "display: flex; gap: 0.375rem;",
                        button {
                            r#type: "button",
                            style: "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-1); color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;",
                            onclick: move |_| {
                                controlled_open.set(true);
                                change_count += 1;
                            },
                            "Open"
                        }
                        button {
                            r#type: "button",
                            style: "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-1); color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;",
                            onclick: move |_| {
                                controlled_open.set(false);
                                change_count += 1;
                            },
                            "Close"
                        }
                    }
                }
                Collapsible {
                    open: controlled_open(),
                    on_open_change: move |next| {
                        controlled_open.set(next);
                        change_count += 1;
                    },
                    CollapsibleTrigger { "Build Pipeline Configuration" }
                    CollapsibleContent {
                        CollapsibleList { style: "max-width: 100%; margin-top: 0.5rem;",
                            CollapsibleItem { "target: wasm32-unknown-unknown" }
                            CollapsibleItem { "opt-level: z (release bundle)" }
                        }
                    }
                }
            }

            div {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
                div { class: "rounded-lg border border-border bg-surface-subtle p-4",
                    div { class: "mb-2 text-xs font-semibold text-foreground", "keep_mounted: true" }
                    Collapsible {
                        default_open: true,
                        keep_mounted: true,
                        CollapsibleTrigger { "Persistent Counter" }
                        CollapsibleContent {
                            div {
                                style: "margin-top: 0.5rem; display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; font-size: 0.75rem;",
                                span { "Saved clicks: {keep_mounted_clicks()}" }
                                button {
                                    r#type: "button",
                                    style: "padding: 0.25rem 0.5rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-1); color: var(--secondary-color-4); cursor: pointer;",
                                    onclick: move |_| keep_mounted_clicks += 1,
                                    "+1"
                                }
                            }
                        }
                    }
                }
                div { class: "rounded-lg border border-border bg-surface-subtle p-4",
                    div { class: "mb-2 text-xs font-semibold text-foreground", "disabled: true" }
                    Collapsible {
                        disabled: true,
                        default_open: false,
                        CollapsibleTrigger { "Locked Section" }
                        CollapsibleContent {
                            div { style: "margin-top: 0.5rem; font-size: 0.75rem;",
                                "This panel cannot be toggled while disabled."
                            }
                        }
                    }
                }
            }

            div { class: "rounded-lg border border-border bg-surface-subtle p-4",
                div { class: "mb-2 text-xs font-semibold text-foreground", "Nested Collapsibles" }
                Collapsible {
                    open: nested_outer(),
                    on_open_change: move |next| {
                        nested_outer.set(next);
                        change_count += 1;
                    },
                    CollapsibleTrigger { "Parent Group (Deployment)" }
                    CollapsibleContent {
                        div { style: "margin-top: 0.5rem; padding-left: 0.875rem; border-left: 2px solid var(--primary-color-6); display: flex; flex-direction: column; gap: 0.5rem;",
                            span { class: "text-xs text-foreground-muted", "Staging environment is green." }
                            Collapsible {
                                open: nested_inner(),
                                on_open_change: move |next| {
                                    nested_inner.set(next);
                                    change_count += 1;
                                },
                                CollapsibleTrigger { "Child Group (Canary Logs)" }
                                CollapsibleContent {
                                    div { style: "margin-top: 0.5rem; font-family: monospace; font-size: 0.7rem; padding: 0.5rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-1);",
                                        "[02:39:22] healthcheck OK (12ms)"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
