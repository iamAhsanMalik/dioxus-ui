use dioxus_components::Item;
use dioxus_components::item::{ItemMediaVariant, ItemVariant};
use dioxus::prelude::*;

const TRACKS: &[(&str, &str, &str, &str)] = &[
    (
        "Midnight City Lights",
        "Neon Dreams",
        "Electric Nights",
        "3:45",
    ),
    (
        "Coffee Shop Conversations",
        "The Morning Brew",
        "Urban Stories",
        "4:05",
    ),
    ("Digital Rain", "Cyber Symphony", "Binary Beats", "3:30"),
];

#[component]
pub fn Demo() -> Element {
    rsx! {
        div {
            display: "flex",
            flex_direction: "column",
            width: "100%",
            max_width: "28rem",

            Item::Group { gap: "1rem",
                for (title , artist , album , duration) in TRACKS.iter() {
                    Item::Root {
                        variant: ItemVariant::Outline,
                        as: move |attrs: Vec<Attribute>| rsx! {
                            a { href: "#", ..attrs,
                                Item::Media { variant: ItemMediaVariant::Image,
                                    img {
                                        src: "https://avatar.vercel.sh/{title}",
                                        alt: "{title}",
                                        style: "filter: grayscale(1)",
                                    }
                                }
                                Item::Content {
                                    Item::Title { "{title} — {album}" }
                                    Item::Description { "{artist}" }
                                }
                                Item::Content { flex: "none",
                                    Item::Description { "{duration}" }
                                }
                            }
                        },
                    }
                }
            }
        }
    }
}
