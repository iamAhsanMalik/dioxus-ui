use dioxus::prelude::*;
use dioxus_components::Collapsible;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-sm min-h-40",
            Collapsible::Root {
                Collapsible::Trigger {
                    b { "Recent Activity" }
                }
                Collapsible::List {
                    Collapsible::Item { "Added a new feature to the collapsible component" }
                    Collapsible::Content {
                        Collapsible::Item { "Fixed a bug in the collapsible component" }
                        Collapsible::Item { "Updated the documentation for the collapsible component" }
                    }
                }
            }
        }
    }
}
