use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};

#[component]
pub fn Demo() -> Element {
    let mut last_clicked = use_signal(|| None::<&'static str>);

    rsx! {
        div { class: "flex w-full max-w-lg flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-6",
            div { class: "flex items-center justify-between gap-2",
                span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                    "Button Variants"
                }
                if let Some(label) = last_clicked() {
                    span { class: "rounded-full border border-border bg-surface px-2.5 py-0.5 text-xs text-foreground-muted",
                        "Clicked: {label}"
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2.5",
                Button { onclick: move |_| last_clicked.set(Some("Primary")), "Primary" }
                Button {
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| last_clicked.set(Some("Secondary")),
                    "Secondary"
                }
                Button {
                    variant: ButtonVariant::Destructive,
                    onclick: move |_| last_clicked.set(Some("Destructive")),
                    "Destructive"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| last_clicked.set(Some("Outline")),
                    "Outline"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| last_clicked.set(Some("Ghost")),
                    "Ghost"
                }
                Button {
                    variant: ButtonVariant::Link,
                    onclick: move |_| last_clicked.set(Some("Link")),
                    "Link"
                }
            }
        }
    }
}
