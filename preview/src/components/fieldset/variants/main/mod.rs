use dioxus::prelude::*;
use dioxus_components::input::Input;
use dioxus_components::label::Label;
use dioxus_components::Fieldset;

#[component]
pub fn Demo() -> Element {
    let mut street = use_signal(String::new);
    let mut city = use_signal(String::new);
    let mut postal = use_signal(String::new);

    let preview = {
        let s = street.read();
        let c = city.read();
        let p = postal.read();
        if s.trim().is_empty() && c.trim().is_empty() && p.trim().is_empty() {
            "42 Jalan Damansara, 47800 Petaling Jaya".to_string()
        } else {
            format!(
                "{}, {} {}",
                if s.trim().is_empty() { "—" } else { s.trim() },
                if p.trim().is_empty() { "—" } else { p.trim() },
                if c.trim().is_empty() { "—" } else { c.trim() }
            )
        }
    };

    let pill_style = "padding: 0.2rem 0.5rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; cursor: pointer;";

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem; display: flex; flex-direction: column; gap: 0.9rem;",

            // Preserves Playwright fieldset.spec.ts: role="group" named "Shipping Address"
            Fieldset::Root {
                Fieldset::Legend { "Shipping Address" }
                div {
                    class: "mt-2",
                    style: "display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 0.75rem;",
                    div {
                        class: "flex flex-col gap-1.5",
                        style: "grid-column: span 2 / span 2;",
                        Label { html_for: "fs-street", "Street" }
                        Input {
                            id: "fs-street",
                            placeholder: "42 Jalan Damansara",
                            value: street(),
                            oninput: move |e: FormEvent| street.set(e.value()),
                        }
                    }
                    div { class: "flex flex-col gap-1.5",
                        Label { html_for: "fs-city", "City" }
                        Input {
                            id: "fs-city",
                            placeholder: "Petaling Jaya",
                            value: city(),
                            oninput: move |e: FormEvent| city.set(e.value()),
                        }
                    }
                    div { class: "flex flex-col gap-1.5",
                        Label { html_for: "fs-postal", "Postal code" }
                        Input {
                            id: "fs-postal",
                            placeholder: "47800",
                            value: postal(),
                            oninput: move |e: FormEvent| postal.set(e.value()),
                        }
                    }
                }
            }

            div {
                class: "rounded-lg border border-border bg-surface-subtle px-3 py-2",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                span { class: "truncate font-mono text-xs text-foreground-muted", "{preview}" }
                div { style: "display: inline-flex; gap: 0.3rem;",
                    button {
                        r#type: "button",
                        style: pill_style,
                        onclick: move |_| {
                            street.set("42 Jalan Damansara".to_string());
                            city.set("Petaling Jaya".to_string());
                            postal.set("47800".to_string());
                        },
                        "Fill Sample"
                    }
                    button {
                        r#type: "button",
                        style: pill_style,
                        onclick: move |_| {
                            street.set(String::new());
                            city.set(String::new());
                            postal.set(String::new());
                        },
                        "Clear"
                    }
                }
            }
        }
    }
}
