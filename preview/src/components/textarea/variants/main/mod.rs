use dioxus::prelude::*;
use dioxus_components::label::Label;
use dioxus_components::textarea::{Textarea, TextareaVariant};

#[component]
pub fn Demo() -> Element {
    let mut description = use_signal(|| "sample text".to_string());

    rsx! {
        div { class: "flex w-full max-w-md flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-2",
                div { class: "flex items-center justify-between",
                    Label { html_for: "default", "Default" }
                    span { class: "text-xs text-foreground-subtle", "{description.read().len()} / 280" }
                }
                Textarea {
                    id: "default",
                    variant: TextareaVariant::Default,
                    placeholder: "Enter your description",
                    value: description,
                    oninput: move |e: FormEvent| description.set(e.value()),
                }
            }
            p {
                id: "textarea-message",
                class: "m-0 rounded-lg border border-border bg-surface px-3 py-2 text-xs text-foreground-muted",
                "Description here: {description}"
            }
        }
    }
}
