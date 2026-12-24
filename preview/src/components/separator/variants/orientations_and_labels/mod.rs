use dioxus::prelude::*;
use dioxus_components::separator::Separator;

#[component]
pub fn Demo() -> Element {
    let mut decorative = use_signal(|| false);
    let mut horizontal = use_signal(|| true);

    let aria_note = if decorative() {
        "decorative: true (hidden from assistive tech)"
    } else {
        "decorative: false (role=\"separator\")"
    };

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-5 rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground", "Orientations, Semantics & Labels" }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Horizontal and vertical dividers, decorative vs semantic ARIA roles, and labeled section rules."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-xs text-foreground-muted",
                    if horizontal() { "horizontal" } else { "vertical" }
                }
            }

            div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center;",
                button {
                    r#type: "button",
                    style: "padding: 0.3rem 0.65rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-2); color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;",
                    onclick: move |_| horizontal.toggle(),
                    if horizontal() { "Switch to Vertical" } else { "Switch to Horizontal" }
                }
                button {
                    r#type: "button",
                    style: "padding: 0.3rem 0.65rem; border-radius: 0.375rem; border: 1px solid var(--primary-color-6); background: var(--primary-color-2); color: var(--secondary-color-4); font-size: 0.75rem; cursor: pointer;",
                    onclick: move |_| decorative.toggle(),
                    if decorative() { "Make Semantic" } else { "Make Decorative" }
                }
            }

            div { class: "rounded-lg border border-border bg-surface-subtle p-4",
                div {
                    style: if horizontal() {
                        "display: flex; flex-direction: column; gap: 0.75rem;"
                    } else {
                        "display: flex; flex-direction: row; align-items: stretch; gap: 1rem; min-height: 5rem;"
                    },
                    div { style: "flex: 1;",
                        div { class: "text-xs font-semibold text-foreground", "Primary Region" }
                        div { class: "mt-1 text-xs text-foreground-muted",
                            "Toggle orientation above to inspect flex-aligned separator geometry."
                        }
                    }
                    Separator {
                        horizontal: horizontal(),
                        decorative: decorative(),
                        style: if horizontal() { "width: 100%;" } else { "align-self: stretch;" },
                    }
                    div { style: "flex: 1;",
                        div { class: "text-xs font-semibold text-foreground", "Secondary Region" }
                        div { class: "mt-1 text-xs text-foreground-muted",
                            "{aria_note}"
                        }
                    }
                }
            }

            div { class: "flex flex-col gap-3 rounded-lg border border-border bg-surface-subtle p-4",
                span { class: "text-xs font-medium text-foreground-muted", "Labeled Horizontal Dividers" }
                div { style: "display: flex; align-items: center; gap: 0.75rem;",
                    Separator { horizontal: true, decorative: true, style: "flex: 1;" }
                    span { class: "text-xs font-medium text-foreground-subtle", "OR" }
                    Separator { horizontal: true, decorative: true, style: "flex: 1;" }
                }
                div { style: "display: flex; align-items: center; gap: 0.75rem;",
                    Separator { horizontal: true, decorative: true, style: "width: 2rem;" }
                    span { class: "rounded-full border border-border bg-surface px-2.5 py-0.5 text-xs font-medium text-foreground",
                        "Section 2 · Metadata"
                    }
                    Separator { horizontal: true, decorative: true, style: "flex: 1;" }
                }
            }

            div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-4",
                span { class: "text-xs font-medium text-foreground-muted", "Vertical Toolbar & Status Bar" }
                div {
                    style: "display: flex; align-items: center; flex-wrap: wrap; gap: 0.75rem; height: 1.5rem; font-size: 0.75rem;",
                    span { class: "font-semibold text-foreground", "Bold" }
                    span { class: "text-foreground-muted", "Italic" }
                    Separator { horizontal: false, decorative: false, aria_label: "Formatting group divider" }
                    span { class: "text-foreground-muted", "Align Left" }
                    span { class: "text-foreground-muted", "Center" }
                    Separator { horizontal: false, decorative: true }
                    span { class: "font-mono text-foreground-subtle", "UTF-8" }
                    Separator { horizontal: false, decorative: true }
                    span { class: "font-mono text-foreground-subtle", "Ln 42, Col 8" }
                }
            }
        }
    }
}
