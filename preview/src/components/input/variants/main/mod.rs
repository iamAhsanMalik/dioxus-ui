use dioxus::prelude::*;
use dioxus_components::input::Input;

#[component]
pub fn Demo() -> Element {
    let mut name = use_signal(String::new);

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex items-center justify-between",
                span { class: "text-sm font-medium text-foreground", "Display name" }
                span { class: "text-xs text-foreground-subtle", "{name.read().len()} chars" }
            }
            Input {
                aria_label: "Enter your name",
                oninput: move |e: FormEvent| name.set(e.value()),
                placeholder: "Enter your name",
                value: name,
            }
            if !name.read().is_empty() {
                p {
                    id: "input-greeting",
                    class: "m-0 rounded-lg border border-border bg-surface px-3 py-2 text-xs font-medium text-foreground-muted",
                    "Hello, {name}!"
                }
            } else {
                p { class: "m-0 text-xs text-foreground-subtle",
                    "Shown on commits, comments, and workspace invites."
                }
            }
        }
    }
}
