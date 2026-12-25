use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::Form;
use dioxus_components::input::Input;
use dioxus_components::label::Label;

#[component]
pub fn Demo() -> Element {
    let mut email = use_signal(String::new);
    let mut workspace = use_signal(String::new);
    let mut submitted = use_signal(|| false);
    let mut error = use_signal(|| None::<&'static str>);

    rsx! {
        div { class: "w-full max-w-md",
            Form::Root {
                novalidate: true,
                onsubmit: move |evt: FormEvent| {
                    evt.prevent_default();
                    if !email.read().contains('@') {
                        submitted.set(false);
                        error.set(Some("Enter a valid email address before submitting."));
                    } else {
                        error.set(None);
                        submitted.set(true);
                    }
                },
                div { class: "flex flex-col gap-1",
                    h3 { class: "m-0 text-base font-semibold text-foreground", "Create workspace" }
                    p { class: "m-0 text-xs text-foreground-subtle",
                        "Set up a new Dioxus Ui project workspace."
                    }
                }
                Form::Field { invalid: error().is_some(),
                    Label { html_for: "form-email", "Work email" }
                    Input {
                        id: "form-email",
                        placeholder: "you@company.com",
                        value: email,
                        oninput: move |e: FormEvent| email.set(e.value()),
                    }
                    if let Some(msg) = error() {
                        Form::Message { error: true, "{msg}" }
                    } else {
                        Form::Message { "We'll send your setup invite here." }
                    }
                }
                Form::Field {
                    Label { html_for: "form-workspace", "Workspace name" }
                    Input {
                        id: "form-workspace",
                        placeholder: "acme-studio",
                        value: workspace,
                        oninput: move |e: FormEvent| workspace.set(e.value()),
                    }
                }
                Form::Actions {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| {
                            email.set(String::new());
                            workspace.set(String::new());
                            error.set(None);
                            submitted.set(false);
                        },
                        "Reset"
                    }
                    Button { r#type: "submit", "Create" }
                }
                div { class: "flex min-h-8 items-center",
                    if submitted() {
                        p { class: "m-0 w-full rounded-md border border-border bg-surface-subtle px-3 py-1.5 text-xs font-medium text-[var(--secondary-success-color)]",
                            "Workspace created for {email}!"
                        }
                    } else {
                        p { class: "m-0 text-xs text-foreground-subtle",
                            "Submit with a valid work email to preview confirmation."
                        }
                    }
                }
            }
        }
    }
}
