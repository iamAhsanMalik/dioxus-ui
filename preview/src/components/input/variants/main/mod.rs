use dioxus::prelude::*;
use dioxus_components::input::Input;

#[component]
pub fn Demo() -> Element {
    let mut name = use_signal(String::new);
    let trimmed = name.read().trim().to_string();
    let initials: String = if trimmed.is_empty() {
        "DX".to_string()
    } else {
        trimmed
            .split_whitespace()
            .filter_map(|w| w.chars().next())
            .take(2)
            .collect::<String>()
            .to_uppercase()
    };
    let handle: String = if trimmed.is_empty() {
        "@username".to_string()
    } else {
        format!(
            "@{}",
            trimmed
                .to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect::<String>()
        )
    };

    let pill_style = "padding: 0.2rem 0.5rem; border-radius: 0.45rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; cursor: pointer;";

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 26rem; display: flex; flex-direction: column; gap: 0.9rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-sm font-semibold text-foreground", "Display Name" }
                span { class: "font-mono text-xs tabular-nums text-foreground-subtle",
                    "{name.read().len()} chars"
                }
            }

            // Preserves exact Playwright anchor: textbox named "Enter your name"
            Input {
                aria_label: "Enter your name",
                oninput: move |e: FormEvent| name.set(e.value()),
                placeholder: "Enter your name",
                value: name,
            }

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.4rem; flex-wrap: wrap;",
                div { style: "display: flex; align-items: center; gap: 0.35rem;",
                    for sample in ["Ahsan Malik", "Dioxus Team"] {
                        button {
                            r#type: "button",
                            style: pill_style,
                            onclick: move |_| name.set(sample.to_string()),
                            "{sample}"
                        }
                    }
                }
                if !trimmed.is_empty() {
                    button {
                        r#type: "button",
                        style: pill_style,
                        onclick: move |_| name.set(String::new()),
                        "Clear"
                    }
                }
            }

            // Live Profile Preview + Playwright #input-greeting
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-3",
                style: "min-height: 3.5rem; display: flex; align-items: center; gap: 0.75rem;",
                span {
                    style: "width: 2.1rem; height: 2.1rem; border-radius: 9999px; background: #4f46e5; color: #ffffff; font-size: 0.74rem; font-weight: 700; display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;",
                    "{initials}"
                }
                div { style: "display: flex; flex-direction: column; gap: 0.1rem; min-width: 0;",
                    if !name.read().is_empty() {
                        p {
                            id: "input-greeting",
                            class: "m-0 text-xs font-semibold text-foreground",
                            "Hello, {name}!"
                        }
                    } else {
                        p { class: "m-0 text-xs font-medium text-foreground-subtle",
                            "Shown on commits, comments, and invites."
                        }
                    }
                    span { class: "font-mono text-xs text-foreground-muted", "{handle}" }
                }
            }
        }
    }
}
