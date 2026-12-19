use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::Item;
use dioxus_components::item::{ItemMediaVariant, ItemSize, ItemVariant};
use dioxus_icons::lucide::{BadgeCheck, ChevronRight};

#[component]
pub fn Demo() -> Element {
    let mut last_action = use_signal(|| None::<&'static str>);

    rsx! {
        div { class: "w-full max-w-lg rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4",
                h3 { class: "text-sm font-semibold text-foreground", "Account & Workspace Items" }
                p { class: "mt-0.5 text-xs text-foreground-muted",
                    "Composable list rows with leading media, descriptions, and trailing actions."
                }
            }
            div { class: "flex flex-col gap-3",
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
            }
            if let Some(action) = last_action() {
                p { class: "mt-3 border-t border-border pt-2.5 text-xs text-foreground-muted",
                    "{action}"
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
