use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::tooltip::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.65rem;",
            for (label, variant, shortcut) in [
                ("Default", TooltipVariant::Default, Some("⌘K")),
                ("Light", TooltipVariant::Light, Some("⌘P")),
                ("Info", TooltipVariant::Info, None),
                ("Warning", TooltipVariant::Warning, None),
                ("Error", TooltipVariant::Error, None),
            ] {
                Tooltip {
                    TooltipTrigger {
                        Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, "{label}" }
                    }
                    TooltipContent {
                        variant,
                        size: TooltipSize::Md,
                        title: Some(format!("{label} Tooltip")),
                        shortcut: shortcut.map(|s| s.to_string()),
                        "Rich tooltip with optional title, arrow, and keyboard shortcut hint."
                    }
                }
            }
        }
    }
}
