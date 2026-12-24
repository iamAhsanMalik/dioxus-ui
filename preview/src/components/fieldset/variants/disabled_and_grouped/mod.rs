use dioxus::prelude::*;
use dioxus_components::input::Input;
use dioxus_components::label::Label;
use dioxus_components::Field;
use dioxus_components::Fieldset;

#[component]
pub fn Demo() -> Element {
    let mut locked = use_signal(|| false);
    let mut billing_invalid = use_signal(|| false);
    let mut city = use_signal(|| "Shah Alam".to_string());
    let mut card_holder = use_signal(|| "Ada Lovelace".to_string());

    rsx! {
        div { class: "flex w-full max-w-lg flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-wrap items-center justify-between gap-2",
                span { class: "text-sm font-semibold text-foreground", "Disabled & Grouped Fieldsets" }
                div { class: "flex items-center gap-2",
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface px-2 py-1 text-xs font-medium text-foreground",
                        style: "cursor: pointer;",
                        onclick: move |_| locked.toggle(),
                        if locked() { "Unlock Shipping" } else { "Disable Shipping" }
                    }
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface px-2 py-1 text-xs font-medium text-foreground",
                        style: "cursor: pointer;",
                        onclick: move |_| billing_invalid.toggle(),
                        if billing_invalid() { "Clear Invalid" } else { "Mark Invalid" }
                    }
                }
            }

            Fieldset::Root {
                legend_id: "fs-shipping-legend".to_string(),
                disabled: locked(),
                Fieldset::Legend { "Shipping Address" }
                div {
                    class: "mt-2 grid grid-cols-1 gap-3",
                    style: "grid-template-columns: repeat(auto-fit, minmax(11rem, 1fr));",
                    div { class: "flex flex-col gap-1",
                        Label { html_for: "fs-dg-street", "Street" }
                        Input { id: "fs-dg-street", placeholder: "12 Persiaran Permai" }
                    }
                    div { class: "flex flex-col gap-1",
                        Label { html_for: "fs-dg-city", "City" }
                        Input {
                            id: "fs-dg-city",
                            value: city(),
                            oninput: move |e: FormEvent| city.set(e.value()),
                        }
                    }
                }
                span { class: "mt-2 text-xs text-foreground-subtle",
                    if locked() {
                        "Fieldset disabled: all child inputs inherit disabled state."
                    } else {
                        "Fieldset active: edit shipping details freely."
                    }
                }
            }

            Fieldset::Root {
                legend_id: "fs-billing-legend".to_string(),
                invalid: billing_invalid(),
                Fieldset::Legend { "Billing Details" }
                div { class: "mt-2 flex flex-col gap-3",
                    Field::Root {
                        id: "fs-dg-holder".to_string(),
                        required: true,
                        invalid: billing_invalid(),
                        Field::Label { "Cardholder name" }
                        Field::Control {
                            value: card_holder(),
                            placeholder: "Name on card",
                            on_value_change: move |v| card_holder.set(v),
                        }
                        if billing_invalid() {
                            Field::Error { "Billing verification failed for this group." }
                        }
                    }
                    Field::Root {
                        id: "fs-dg-zip".to_string(),
                        Field::Label { "Billing postal code" }
                        Field::Control { placeholder: "40000" }
                        Field::Description { "Matches the address on your bank statement." }
                    }
                }
            }

            div { class: "flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-surface px-3 py-2 font-mono text-xs text-foreground-muted",
                span { if locked() { "shipping: disabled" } else { "shipping: enabled" } }
                span { if billing_invalid() { "billing: invalid" } else { "billing: valid" } }
            }
        }
    }
}
