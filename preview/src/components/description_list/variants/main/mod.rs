use dioxus_components::description_list::{
    DescriptionDetails, DescriptionItem, DescriptionList, DescriptionTerm,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "width: 100%; max-width: 32rem;",
            DescriptionList {
                columns: 2,
                bordered: true,
                DescriptionItem {
                    DescriptionTerm { "Framework" }
                    DescriptionDetails { "Dioxus 0.8" }
                }
                DescriptionItem {
                    DescriptionTerm { "Architecture" }
                    DescriptionDetails { "Headless Primitives" }
                }
                DescriptionItem {
                    DescriptionTerm { "License" }
                    DescriptionDetails { "MIT / Apache-2.0" }
                }
                DescriptionItem {
                    DescriptionTerm { "Status" }
                    DescriptionDetails { "Production Ready" }
                }
            }
        }
    }
}
