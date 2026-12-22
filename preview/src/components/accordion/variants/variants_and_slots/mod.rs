use dioxus::prelude::*;
use dioxus_components::accordion::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.4rem; width: 100%; max-width: 34rem;",
            Accordion {
                variant: AccordionVariant::Separated,
                icon_position: AccordionIconPosition::Left,
                allow_multiple_open: true,
                full_width: true,
                AccordionItem { index: 0usize,
                    AccordionTrigger {
                        subtitle: Some("Pure Rust core + zero framework JS".to_string()),
                        badge: Some("Stable".to_string()),
                        "Separated Variant with Left Chevron"
                    }
                    AccordionContent {
                        "Supports subtitle, badge, custom expand icons, and multiple simultaneous open panels."
                    }
                }
                AccordionItem { index: 1usize,
                    AccordionTrigger {
                        subtitle: Some("Switch themes without rewriting content".to_string()),
                        badge: Some("v2.0".to_string()),
                        "Declarative Theme Layers"
                    }
                    AccordionContent {
                        "Scoped CSS variables keep admin chrome and published site styles strictly isolated."
                    }
                }
            }
            Accordion {
                variant: AccordionVariant::Bordered,
                size: AccordionSize::Sm,
                full_width: true,
                AccordionItem { index: 0usize,
                    AccordionTrigger { "Bordered Compact Accordion" }
                    AccordionContent { "Ideal for dense inspector sidebars and settings panels." }
                }
                AccordionItem { index: 1usize,
                    AccordionTrigger { "Zero-JS Static Output" }
                    AccordionContent { "Compiles cleanly to native HTML details/summary on edge builds." }
                }
            }
        }
    }
}
