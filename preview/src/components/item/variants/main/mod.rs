use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::item::{ItemMediaVariant, ItemSize, ItemVariant};
use dioxus_components::Item;
use dioxus_icons::lucide::{BadgeCheck, ChevronRight};

#[component]
pub fn Demo() -> Element {
    let mut last_action = use_signal(|| None::<&'static str>);
    let mut muted_style = use_signal(|| false);

    let variant = if muted_style() {
        ItemVariant::Muted
    } else {
        ItemVariant::Outline
    };

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.2rem 0.55rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 32rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                span { class: "text-sm font-semibold text-foreground", "Account Security" }
                div { style: "display: inline-flex; gap: 0.25rem;",
                    button {
                        r#type: "button",
                        style: pill_style(!muted_style()),
                        onclick: move |_| muted_style.set(false),
                        "Outline"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(muted_style()),
                        onclick: move |_| muted_style.set(true),
                        "Muted"
                    }
                }
            }

            // Preserves Playwright item.spec.ts: "Two-factor authentication", "Configure", verified link
            Item::Root { variant,
                Item::Content {
                    Item::Title { "Two-factor authentication" }
                    Item::Description { "Require a passkey or authenticator code on new devices." }
                }
                Item::Actions {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| last_action.set(Some("Opened 2FA configuration")),
                        "Configure"
                    }
                }
            }

            Item::Root {
                variant,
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

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "min-height: 2.2rem; display: flex; align-items: center;",
                if let Some(action) = last_action() {
                    p { class: "m-0 text-xs font-medium text-foreground", "{action}" }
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
