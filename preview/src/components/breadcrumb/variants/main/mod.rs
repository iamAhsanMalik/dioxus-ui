use dioxus::prelude::*;
use dioxus_components::Breadcrumb;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Breadcrumb::Root {
            Breadcrumb::List {
                Breadcrumb::Item { Breadcrumb::Link { href: "#home", "Home" } }
                Breadcrumb::Separator {}
                Breadcrumb::Item { Breadcrumb::Ellipsis {} }
                Breadcrumb::Separator {}
                Breadcrumb::Item { Breadcrumb::Link { href: "#components", "Components" } }
                Breadcrumb::Separator {}
                Breadcrumb::Item { Breadcrumb::Page { "Breadcrumb" } }
            }
        }
    }
}
