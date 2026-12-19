use dioxus::prelude::*;
use dioxus_components::separator::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-5 shadow-sm",
            div {
                h3 { class: "text-sm font-semibold text-foreground", "Dioxus Ui Primitives" }
                p { class: "mt-1 text-xs text-foreground-muted",
                    "Accessible, unstyled building blocks for Rust web, desktop, and mobile apps."
                }
            }
            Separator {
                class: "my-4 w-full",
                horizontal: true,
                decorative: true,
            }
            div { class: "flex h-5 items-center gap-3 text-xs font-medium text-foreground-muted",
                span { class: "text-foreground", "Documentation" }
                Separator { horizontal: false, decorative: true }
                span { "Components" }
                Separator { horizontal: false, decorative: true }
                span { "Themes" }
                Separator { horizontal: false, decorative: true }
                span { "Changelog" }
            }
        }
    }
}
