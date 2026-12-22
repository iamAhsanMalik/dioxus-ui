use dioxus::prelude::*;
use dioxus_components::card::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 0.9rem; width: 100%;",
            Card { variant: CardVariant::Elevated, accent: CardAccent::Top, accent_color: Some("var(--dx-accent)".to_string()),
                CardHeader {
                    CardEyebrow { "Elevated + Top Accent" }
                    CardTitle { "Pro Workspace" }
                    CardDescription { "Subtle elevation with a branded top highlight bar." }
                }
            }
            Card { variant: CardVariant::Outline, accent: CardAccent::Left, accent_color: Some("#10b981".to_string()),
                CardHeader {
                    CardEyebrow { "Outline + Left Accent" }
                    CardTitle { "Edge Deploy" }
                    CardDescription { "Crisp border with semantic left accent indicator." }
                }
            }
            Card { variant: CardVariant::Filled,
                CardHeader {
                    CardEyebrow { "Filled Surface" }
                    CardTitle { "Muted Panel" }
                    CardDescription { "Soft surface contrast for grouped settings." }
                }
            }
            Card { variant: CardVariant::Ghost, interactive: true,
                CardHeader {
                    CardEyebrow { "Ghost + Interactive" }
                    CardTitle { "Hoverable Card" }
                    CardDescription { "Minimal container that responds cleanly to pointer hover." }
                }
            }
        }
    }
}
