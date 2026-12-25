use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::Item;
use dioxus_components::item::{ItemMediaVariant, ItemSize, ItemVariant};
use dioxus_icons::lucide::{BadgeCheck, ChevronRight};

#[component]
pub fn Demo() -> Element {
    let mut last_action = use_signal(|| None::<&'static str>);

    rsx! {
        div { class: "flex w-full max-w-lg flex-col gap-3",
            Item::Root { variant: ItemVariant::Outline,
                Item::Content {
                    Item::Title { "Two-factor authentication" }
                    Item::Description { "Require a passkey or authenticator code on new devices." }
                }
                Item::Actions {
                    Button {
                        variant: ButtonVariant::Outline,
                        onclick: move |_| last_action.set(Some("Opened 2FA configuration")),
                        "Configure"
                    }
                }
            }

            Item::Root {
                variant: ItemVariant::Outline,
                size: ItemSize::Sm,
                as: move |attrs: Vec<Attribute>| rsx! {
                    a {
                        href: "#",
                        onclick: move |evt| {
                            evt.prevent_default();
                            last_action.set(Some("Opened verified profile details"));
                        },
                        ..attrs,
                        Item::Media { variant: ItemMediaVariant::Icon, BadgeCheckIcon {} }
                        Item::Content {
                            Item::Title { "Your profile has been verified." }
                        }
                        Item::Actions { ChevronRightIcon {} }
                    }
                },
            }

            div { class: "flex min-h-6 items-center",
                if let Some(action) = last_action() {
                    p { class: "m-0 text-xs font-medium text-foreground-muted", "{action}" }
                } else {
                    p { class: "m-0 text-xs text-foreground-subtle",
                        "Select Configure or click the verified row to test actions."
                    }
                }
            }
        }
    }
}

#[component]
fn BadgeCheckIcon() -> Element {
    rsx! {
        BadgeCheck { size: "20" }
    }
}

#[component]
fn ChevronRightIcon() -> Element {
    rsx! {
        ChevronRight { size: "16" }
    }
}
