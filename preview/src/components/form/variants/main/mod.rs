use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::input::Input;
use dioxus_components::label::Label;
use dioxus_components::Form;

#[component]
pub fn Demo() -> Element {
    let mut email = use_signal(String::new);
    let mut workspace = use_signal(String::new);
    let mut submitted = use_signal(|| false);
    let mut error = use_signal(|| None::<&'static str>);

    let slug = {
        let w = workspace.read();
        let trimmed = w.trim();
        if trimmed.is_empty() {
            "acme-studio".to_string()
        } else {
            trimmed
                .to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect()
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 28rem;",

            // Preserves all Playwright form.spec.ts anchors (#form-email, #form-workspace, Create, Reset, alert, confirmation)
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
                div { style: "display: flex; align-items: flex-start; justify-content: space-between; gap: 0.5rem;",
                    div { class: "flex flex-col gap-1",
                        h3 { class: "m-0 text-base font-semibold text-foreground", "Create workspace" }
                        p { class: "m-0 text-xs text-foreground-subtle",
                            "Set up a new Dioxus Ui project workspace."
                        }
                    }
                    span {
                        style: if submitted() {
                            "padding: 0.14rem 0.5rem; border-radius: 9999px; background: rgba(16,185,129,0.16); color: #10b981; font-size: 0.68rem; font-weight: 600; white-space: nowrap;"
                        } else if error().is_some() {
                            "padding: 0.14rem 0.5rem; border-radius: 9999px; background: rgba(239,68,68,0.16); color: #ef4444; font-size: 0.68rem; font-weight: 600; white-space: nowrap;"
                        } else {
                            "padding: 0.14rem 0.5rem; border-radius: 9999px; border: 1px solid var(--border, #334155); font-size: 0.68rem; font-weight: 500; white-space: nowrap;"
                        },
                        if submitted() {
                            "Created"
                        } else if error().is_some() {
                            "Needs fix"
                        } else {
                            "Draft"
                        }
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
                    span { class: "font-mono text-xs text-foreground-subtle",
                        "https://{slug}.dioxus.cloud"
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
