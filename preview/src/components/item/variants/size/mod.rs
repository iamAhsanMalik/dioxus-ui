use dioxus_components::Item;
use dioxus_components::item::{ItemSize, ItemVariant};
use crate::components::button::{Button, ButtonVariant};
use dioxus::prelude::*;
use dioxus_icons::lucide::{BadgeCheck, ChevronRight};

#[component]
pub fn Demo() -> Element {
    rsx! {
        div {
            display: "flex",
            flex_direction: "column",
            gap: "1.5rem",
            width: "100%",
            max_width: "28rem",

            Item::Root { variant: ItemVariant::Outline,
                Item::Content {
                    Item::Title { "Basic Item" }
                    Item::Description { "A simple item with title and description." }
                }
                Item::Actions {
                    Button { variant: ButtonVariant::Outline, "Action" }
                }
            }

            Item::Root {
                variant: ItemVariant::Outline,
                size: ItemSize::Sm,
                as: move |attrs: Vec<Attribute>| rsx! {
                    a { href: "#", ..attrs,
                        Item::Media {
                            BadgeCheckIcon {}
                        }
                        Item::Content {
                            Item::Title { "Your profile has been verified." }
                        }
                        Item::Actions {
                            ChevronRightIcon {}
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn BadgeCheckIcon() -> Element {
    rsx! {
        BadgeCheck { size: "20" }
    }
}

#[component]
fn ChevronRightIcon() -> Element {
    rsx! {
        ChevronRight { size: "16" }
    }
}
