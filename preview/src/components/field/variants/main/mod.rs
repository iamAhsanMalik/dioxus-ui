use dioxus::prelude::*;
use dioxus_components::Field;

#[component]
pub fn Demo() -> Element {
    let mut email = use_signal(String::new);
    let is_invalid = move || !email.read().contains('@');

    let pill_style = "padding: 0.2rem 0.5rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; cursor: pointer;";

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 26rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-sm font-semibold text-foreground", "Validated Field" }
                span {
                    style: if is_invalid() {
                        "padding: 0.14rem 0.5rem; border-radius: 9999px; background: rgba(239,68,68,0.16); color: #ef4444; font-size: 0.68rem; font-weight: 600;"
                    } else {
                        "padding: 0.14rem 0.5rem; border-radius: 9999px; background: rgba(16,185,129,0.16); color: #10b981; font-size: 0.68rem; font-weight: 600;"
                    },
                    if is_invalid() { "Invalid" } else { "Valid" }
                }
            }

            // Preserves Playwright field.spec.ts: label "Work email", initially aria-invalid="true" + alert message
            Field::Root {
                invalid: is_invalid(),
                Field::Label { "Work email" }
                Field::Control {
                    placeholder: "name@company.com",
                    value: email(),
                    on_value_change: move |v| email.set(v),
                }
                Field::Description { "Used for workspace alerts and billing receipts." }
                div { class: "min-h-5",
                    if is_invalid() {
                        Field::Error { "Please enter a valid work email." }
                    }
                }
            }

            div {
                class: "border-t border-border pt-3",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                span { class: "text-xs text-foreground-subtle", "Quick test:" }
                div { style: "display: inline-flex; gap: 0.3rem;",
                    button {
                        r#type: "button",
                        style: pill_style,
                        onclick: move |_| email.set("dev@dioxus.dev".to_string()),
                        "Valid Email"
                    }
                    button {
                        r#type: "button",
                        style: pill_style,
                        onclick: move |_| email.set("invalid".to_string()),
                        "Invalid"
                    }
                    button {
                        r#type: "button",
                        style: pill_style,
                        onclick: move |_| email.set(String::new()),
                        "Clear"
                    }
                }
            }
        }
    }
}
