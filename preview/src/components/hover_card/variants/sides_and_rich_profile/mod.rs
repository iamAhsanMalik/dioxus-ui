use dioxus::prelude::*;
use dioxus_components::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};
use dioxus_primitives::{ContentAlign, ContentSide};

#[component]
fn ProfileCardBody(
    initials: &'static str,
    name: &'static str,
    handle: &'static str,
    bio: &'static str,
    meta: &'static str,
) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem; width: 17rem; padding: 1rem; text-align: left;",
            div { style: "display: flex; align-items: center; gap: 0.75rem;",
                div {
                    style: "width: 2.5rem; height: 2.5rem; border-radius: 9999px; display: flex; align-items: center; justify-content: center; font-size: 0.875rem; font-weight: 700; border: 1px solid var(--primary-color-6); background: var(--primary-color-2); color: var(--secondary-color-4);",
                    "{initials}"
                }
                div { style: "display: flex; flex-direction: column;",
                    span { class: "text-sm font-semibold text-foreground", "{name}" }
                    span { class: "text-xs text-foreground-subtle", "{handle}" }
                }
            }
            p { style: "margin: 0; font-size: 0.75rem; line-height: 1.5;", class: "text-foreground-muted",
                "{bio}"
            }
            div {
                style: "display: flex; align-items: center; justify-content: space-between; padding-top: 0.625rem; border-top: 1px solid var(--primary-color-6); font-size: 0.7rem;",
                class: "text-foreground-subtle",
                span { "{meta}" }
                span { style: "font-family: monospace;", "Escape to close" }
            }
        }
    }
}

#[component]
pub fn Demo() -> Element {
    let mut controlled_open = use_signal(|| false);
    let mut close_on_escape = use_signal(|| true);
    let mut selected_align = use_signal(|| ContentAlign::Center);
    let mut last_event = use_signal(|| "Hover a trigger to inspect card placement".to_string());

    let align_label = match selected_align() {
        ContentAlign::Start => "Start",
        ContentAlign::Center => "Center",
        ContentAlign::End => "End",
    };

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-5 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Sides, Alignment & Rich Profile" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "All ContentSide placements, ContentAlign options, controlled open state, disabled trigger, and close_on_escape."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-xs text-foreground-muted",
                    "align: {align_label}"
                }
            }

            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-wrap: wrap; gap: 0.375rem; align-items: center;",
                    span { class: "text-xs text-foreground-muted", "Align:" }
                    for (label, align) in [
                        ("Start", ContentAlign::Start),
                        ("Center", ContentAlign::Center),
                        ("End", ContentAlign::End),
                    ] {
                        button {
                            r#type: "button",
                            style: if selected_align() == align {
                                "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--dx-accent); background: var(--dx-accent); color: #fff; font-size: 0.75rem; font-weight: 600; cursor: pointer;"
                            } else {
                                "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: transparent; color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;"
                            },
                            onclick: move |_| selected_align.set(align),
                            "{label}"
                        }
                    }
                }
                button {
                    r#type: "button",
                    style: "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-2); color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;",
                    onclick: move |_| close_on_escape.toggle(),
                    if close_on_escape() { "close_on_escape: true" } else { "close_on_escape: false" }
                }
            }

            div {
                style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 0.75rem; min-height: 9rem; padding: 2rem 1rem;",
                class: "rounded-lg border border-border bg-surface-subtle",
                for (label, side) in [
                    ("Top", ContentSide::Top),
                    ("Right", ContentSide::Right),
                    ("Bottom", ContentSide::Bottom),
                    ("Left", ContentSide::Left),
                ] {
                    HoverCard {
                        on_open_change: move |open| {
                            last_event.set(format!("{label} card → open: {open}"));
                        },
                        HoverCardTrigger {
                            style: "display: inline-flex; align-items: center; gap: 0.375rem; padding: 0.375rem 0.875rem; border-radius: 9999px; border: 1px solid var(--primary-color-6); background: var(--primary-color-1); font-size: 0.75rem; font-weight: 500; cursor: pointer;",
                            "{label}"
                        }
                        HoverCardContent {
                            side,
                            align: selected_align(),
                            close_on_escape: close_on_escape(),
                            ProfileCardBody {
                                initials: "DX",
                                name: "Dioxus UI",
                                handle: "@dioxuslabs",
                                bio: "Accessible, unstyled Rust primitives styled with CSS modules and theme tokens.",
                                meta: "side: ContentSide",
                            }
                        }
                    }
                }
            }

            div {
                style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.75rem;",
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                div { style: "display: flex; align-items: center; gap: 0.75rem;",
                    HoverCard {
                        open: controlled_open(),
                        on_open_change: move |open| {
                            controlled_open.set(open);
                            last_event.set(format!("Controlled card → open: {open}"));
                        },
                        HoverCardTrigger {
                            style: "padding: 0.375rem 0.875rem; border-radius: 0.5rem; border: 1px solid var(--dx-accent); background: var(--primary-color-1); font-size: 0.75rem; font-weight: 600; cursor: pointer;",
                            "@alice · Controlled"
                        }
                        HoverCardContent {
                            side: ContentSide::Bottom,
                            align: ContentAlign::Start,
                            force_mount: false,
                            close_on_escape: close_on_escape(),
                            ProfileCardBody {
                                initials: "AR",
                                name: "Alice Rahman",
                                handle: "@alice · Principal Engineer",
                                bio: "Maintaining cross-platform layout primitives, keyboard navigation, and accessibility audits.",
                                meta: "142 PRs · 38 reviews",
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        style: "padding: 0.25rem 0.625rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: transparent; color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;",
                        onclick: move |_| controlled_open.toggle(),
                        if controlled_open() { "Force Close" } else { "Force Open" }
                    }
                }
                HoverCard {
                    disabled: true,
                    HoverCardTrigger {
                        style: "padding: 0.375rem 0.875rem; border-radius: 0.5rem; border: 1px dashed var(--primary-color-6); opacity: 0.55; font-size: 0.75rem; cursor: not-allowed;",
                        "Disabled Trigger"
                    }
                    HoverCardContent {
                        side: ContentSide::Top,
                        div { style: "padding: 0.75rem; font-size: 0.75rem;", "Never shown when disabled." }
                    }
                }
            }

            div { class: "flex items-center justify-between border-t border-border pt-3 text-xs text-foreground-muted",
                span { "Last lifecycle event" }
                span { class: "font-mono text-foreground", "{last_event()}" }
            }
        }
    }
}
