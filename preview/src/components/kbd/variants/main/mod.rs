use dioxus_components::kbd::{Kbd, KbdGroup};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        KbdGroup {
            Kbd { "Ctrl" }
            Kbd { "Shift" }
            Kbd { "P" }
        }
    }
}
