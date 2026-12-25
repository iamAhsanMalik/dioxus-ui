use dioxus::prelude::*;
use dioxus_components::input::Input;
use dioxus_components::label::Label;

#[component]
pub fn Demo() -> Element {
    let mut name = use_signal(String::new);
    let mut focused = use_signal(|| false);

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 24rem; display: flex; flex-direction: column; gap: 0.85rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                span { class: "text-sm font-semibold text-foreground", "Accessible Label Binding" }
                span {
                    style: if focused() {
                        "padding: 0.14rem 0.5rem; border-radius: 9999px; background: rgba(79,70,229,0.16); color: #818cf8; font-size: 0.68rem; font-weight: 600;"
                    } else {
                        "padding: 0.14rem 0.5rem; border-radius: 9999px; border: 1px solid var(--border, #334155); font-size: 0.68rem; font-weight: 500;"
                    },
                    if focused() { "Focused" } else { "Idle" }
                }
            }

            // Preserves Playwright label.spec.ts: label[for="name"] focuses #name
            div { style: "display: flex; flex-direction: column; gap: 0.4rem;",
                Label { html_for: "name", "Name" }
                Input {
                    id: "name",
                    placeholder: "Enter your name",
                    value: name(),
                    oninput: move |e: FormEvent| name.set(e.value()),
                    onfocus: move |_| focused.set(true),
                    onblur: move |_| focused.set(false),
                }
            }

            span { class: "text-xs text-foreground-subtle",
                if name.read().trim().is_empty() {
                    "Click the \"Name\" label above to move focus straight into the input."
                } else {
                    "Bound value: {name()}"
                }
            }
        }
    }
}
