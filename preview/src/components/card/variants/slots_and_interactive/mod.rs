use dioxus::prelude::*;
use dioxus_components::badge::{Badge, BadgeSize, BadgeStyle, BadgeVariant};
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::card::*;

#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| false);
    let mut loading = use_signal(|| false);

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%; max-width: 34rem;",
            Card {
                variant: CardVariant::Outline,
                selectable: true,
                selected: selected(),
                on_select: Some(EventHandler::new(move |next| selected.set(next))),
                collapsible: true,
                loading: loading(),
                CardHeader { border: true,
                    CardEyebrow { "Release v0.8" }
                    CardTitle { "Zero-JS Edge Compiler" }
                    CardDescription { "Click card to toggle selection, or collapse the body below." }
                    CardAction {
                        CardCollapseTrigger { "Toggle" }
                    }
                }
                CardBody {
                    CardTags {
                        Badge { variant: BadgeVariant::Success, surface: BadgeStyle::Soft, size: BadgeSize::Sm, "0 KB JS" }
                        Badge { variant: BadgeVariant::Info, surface: BadgeStyle::Soft, size: BadgeSize::Sm, "Rust 2024" }
                        Badge { variant: BadgeVariant::Secondary, surface: BadgeStyle::Outline, size: BadgeSize::Sm,
                            if selected() { "Selected" } else { "Unselected" }
                        }
                    }
                    CardInset { variant: CardInsetVariant::Monospace,
                        "cargo test --workspace --locked"
                    }
                }
                CardDivider {}
                CardFooter { align: CardFooterAlign::Between, border: true,
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| loading.toggle(),
                        if loading() { "Stop Loading" } else { "Preview Loading State" }
                    }
                    CardActions {
                        Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, "Docs" }
                        Button { variant: ButtonVariant::Primary, size: ButtonSize::Sm, "Deploy" }
                    }
                }
            }
        }
    }
}
