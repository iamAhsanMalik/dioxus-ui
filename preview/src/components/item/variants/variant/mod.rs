use dioxus_components::Item;
use dioxus_components::item::ItemVariant;
use crate::components::button::{Button, ButtonVariant};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div {
            display: "flex",
            flex_direction: "column",
            gap: "1.5rem",
            width: "100%",
            max_width: "28rem",

            Item::Root {
                Item::Content {
                    Item::Title { "Default Variant" }
                    Item::Description {
                        "Standard styling with subtle background and borders."
                    }
                }
                Item::Actions {
                    Button { variant: ButtonVariant::Outline, "Open" }
                }
            }

            Item::Root { variant: ItemVariant::Outline,
                Item::Content {
                    Item::Title { "Outline Variant" }
                    Item::Description {
                        "Outlined style with clear borders and transparent background."
                    }
                }
                Item::Actions {
                    Button { variant: ButtonVariant::Outline, "Open" }
                }
            }

            Item::Root { variant: ItemVariant::Muted,
                Item::Content {
                    Item::Title { "Muted Variant" }
                    Item::Description {
                        "Subdued appearance with muted colors for secondary content."
                    }
                }
                Item::Actions {
                    Button { variant: ButtonVariant::Outline, "Open" }
                }
            }
        }
    }
}
