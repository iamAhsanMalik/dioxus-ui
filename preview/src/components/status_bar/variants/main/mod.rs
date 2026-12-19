use dioxus_components::status_bar::{
    StatusBar, StatusBarItem, StatusBarSection, StatusBarSeparator, StatusSectionAlign,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "width: 100%; max-width: 36rem;",
            StatusBar {
                StatusBarSection {
                    align: StatusSectionAlign::Start,
                    StatusBarItem { "Branch: main" }
                    StatusBarItem { "0 Errors" }
                }
                StatusBarSeparator {}
                StatusBarSection {
                    align: StatusSectionAlign::End,
                    StatusBarItem { "Ln 42, Col 8" }
                    StatusBarItem { "UTF-8" }
                }
            }
        }
    }
}
