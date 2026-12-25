use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_components::world_map::{MapProjection, MapTheme};
use dioxus_components::WorldMap;

#[component]
pub fn Demo() -> Element {
    let values = HashMap::from([
        ("United States of America".to_string(), 92.0),
        ("Germany".to_string(), 78.0),
        ("United Kingdom".to_string(), 74.0),
        ("Japan".to_string(), 81.0),
        ("Malaysia".to_string(), 69.0),
        ("Australia".to_string(), 64.0),
        ("Brazil".to_string(), 52.0),
        ("India".to_string(), 61.0),
        ("France".to_string(), 71.0),
        ("Canada".to_string(), 68.0),
    ]);

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-4",
            style: "max-width: 56rem;",
            WorldMap::Root {
                initial_projection: MapProjection::Flat,
                initial_theme: MapTheme::AppleDark,
                country_values: values,
                show_country_labels: true,
                width: 860.0,
                height: 390.0,
                WorldMap::Controls {}
                WorldMap::Canvas {}
                WorldMap::Legend {}
                WorldMap::Tooltip {}
                WorldMap::CountryCard {}
            }
        }
    }
}
