use dioxus::prelude::*;
use dioxus_components::Breadcrumb;
use dioxus_components::breadcrumb::Breadcrumb;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-lg flex-col gap-2 rounded-xl border border-border bg-surface-subtle p-5",
            span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                "Current Location"
            }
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
}
