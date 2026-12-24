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
        div { class: "w-full max-w-lg",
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
