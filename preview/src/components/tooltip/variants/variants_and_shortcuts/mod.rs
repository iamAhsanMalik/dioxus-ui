use dioxus::prelude::*;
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
                        class: "inline-flex items-center gap-2 rounded-lg border border-border bg-surface px-3 py-1.5 text-sm font-medium text-foreground",
                        "{label}"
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
