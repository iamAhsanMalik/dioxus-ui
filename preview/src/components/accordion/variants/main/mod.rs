use dioxus::prelude::*;
use dioxus_components::Accordion;

const ITEMS: &[(&str, &str, bool)] = &[
    (
        "Is Dioxus Ui accessible by default?",
        "Yes. Every interactive component is built on dioxus-primitives with WAI-ARIA roles, roving focus, and full keyboard navigation.",
        false,
    ),
    (
        "Can I customize the styling?",
        "All components use CSS custom properties and scoped CSS modules, so you can override tokens or wrap primitives with your own styles.",
        false,
    ),
    (
        "Disabled section example",
        "This panel is disabled to demonstrate keyboard focus skipping and aria-disabled handling.",
        true,
    ),
    (
        "Does it work across Web, Desktop, and SSR?",
        "Yes. Primitives avoid raw eval scripts and degrade cleanly on SSR and native targets while using typed web-sys bindings on WASM.",
        false,
    ),
];

#[component]
pub fn Demo() -> Element {
    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 34rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Frequently Asked Questions" }
                    span { class: "text-xs text-foreground-subtle",
                        "Single-open disclosure with ArrowUp / ArrowDown roving focus (skips disabled items)."
                    }
                }
                span {
                    class: "font-mono text-xs text-foreground-subtle",
                    style: "padding: 0.15rem 0.5rem; border-radius: 9999px; border: 1px solid var(--border, #334155); white-space: nowrap;",
                    "4 topics"
                }
            }

            // Preserves exact Playwright accordion.spec.ts structure (item 2 disabled)
            Accordion::Root { allow_multiple_open: false, horizontal: false,
                for (i, (title, body, disabled)) in ITEMS.iter().copied().enumerate() {
                    Accordion::Item { index: i, disabled,
                        Accordion::Trigger { "{title}" }
                        Accordion::Content {
                            div { padding_bottom: "1rem",
                                p { margin: "0", "{body}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
