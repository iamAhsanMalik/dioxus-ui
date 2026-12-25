use dioxus::prelude::*;
use dioxus_components::DescriptionList;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-xl",
            DescriptionList::Root { columns: 2, bordered: true,
                DescriptionList::Item {
                    DescriptionList::Term { "Framework" }
                    DescriptionList::Details { "Dioxus 0.8" }
                }
                DescriptionList::Item {
                    DescriptionList::Term { "Architecture" }
                    DescriptionList::Details { "Headless Primitives" }
                }
                DescriptionList::Item {
                    DescriptionList::Term { "License" }
                    DescriptionList::Details { "MIT / Apache-2.0" }
                }
                DescriptionList::Item {
                    DescriptionList::Term { "Status" }
                    DescriptionList::Details { "Production Ready" }
                }
            }
        }
    }
}
