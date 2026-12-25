use dioxus::prelude::*;
use dioxus_components::separator::*;

#[component]
pub fn Demo() -> Element {
    let mut active_tab = use_signal(|| "Documentation");

    let summary = match active_tab() {
        "Components" => "89 styled compound components with full CSS ownership.",
        "Themes" => "Switch Neutral, Ocean, Emerald, and Rose palettes via data-accent.",
        "Changelog" => "Dioxus 0.8 release notes, Blitz CSS guards, and a11y updates.",
        _ => "Getting started, CLI installation, and WAI-ARIA architecture guides.",
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column;",

            div { style: "display: flex; align-items: flex-start; justify-content: space-between; gap: 0.75rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.2rem;",
                    h4 { class: "m-0 text-sm font-semibold leading-none text-foreground",
                        "Dioxus Ui Primitives"
                    }
                    p { class: "m-0 text-xs text-foreground-muted",
                        "Accessible, unstyled building blocks for Rust web, desktop, and mobile apps."
                    }
                }
                span {
                    class: "font-mono text-xs text-foreground-subtle",
                    style: "padding: 0.15rem 0.45rem; border-radius: 0.375rem; border: 1px solid var(--border, #334155); white-space: nowrap;",
                    "v0.8"
                }
            }

            // Preserves exact Playwright counts: 1 horizontal + 3 vertical decorative separators (4 role="none")
            Separator {
                class: "my-4 w-full",
                horizontal: true,
                decorative: true,
            }

            div { class: "flex h-5 items-center gap-3 text-xs font-medium text-foreground-muted",
                button {
                    r#type: "button",
                    style: "background: transparent; border: none; padding: 0; cursor: pointer; font: inherit;",
                    class: if active_tab() == "Documentation" { "font-semibold text-foreground" } else { "text-foreground-muted" },
                    onclick: move |_| active_tab.set("Documentation"),
                    "Documentation"
                }
                Separator { horizontal: false, decorative: true }
                button {
                    r#type: "button",
                    style: "background: transparent; border: none; padding: 0; cursor: pointer; font: inherit;",
                    class: if active_tab() == "Components" { "font-semibold text-foreground" } else { "text-foreground-muted" },
                    onclick: move |_| active_tab.set("Components"),
                    "Components"
                }
                Separator { horizontal: false, decorative: true }
                button {
                    r#type: "button",
                    style: "background: transparent; border: none; padding: 0; cursor: pointer; font: inherit;",
                    class: if active_tab() == "Themes" { "font-semibold text-foreground" } else { "text-foreground-muted" },
                    onclick: move |_| active_tab.set("Themes"),
                    "Themes"
                }
                Separator { horizontal: false, decorative: true }
                button {
                    r#type: "button",
                    style: "background: transparent; border: none; padding: 0; cursor: pointer; font: inherit;",
                    class: if active_tab() == "Changelog" { "font-semibold text-foreground" } else { "text-foreground-muted" },
                    onclick: move |_| active_tab.set("Changelog"),
                    "Changelog"
                }
            }

            div {
                class: "mt-4 rounded-lg border border-border bg-surface-subtle px-3 py-2 text-xs text-foreground-muted",
                "{summary}"
            }
        }
    }
}
