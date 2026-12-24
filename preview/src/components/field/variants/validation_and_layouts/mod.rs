use dioxus::prelude::*;
use dioxus_components::Field;

#[component]
pub fn Demo() -> Element {
    let mut email = use_signal(String::new);
    let mut username = use_signal(|| "ada_dev".to_string());
    let mut password = use_signal(|| "short".to_string());
    let mut show_policy_error = use_signal(|| true);

    let email_invalid = move || !email.read().is_empty() && !email.read().contains('@');
    let email_missing = move || email.read().trim().is_empty();
    let pw_len = password.read().len();
    let password_invalid = move || password.read().len() < 8;
    let form_valid = !email_missing() && !email_invalid() && !password_invalid();

    rsx! {
        div { class: "flex w-full max-w-lg flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex items-center justify-between gap-2",
                span { class: "text-sm font-semibold text-foreground", "Validation & Field Layouts" }
                span { class: "rounded-md border border-border bg-surface px-2 py-1 font-mono text-xs text-foreground-muted",
                    if form_valid { "Form: Valid" } else { "Form: Needs input" }
                }
            }

            div {
                class: "grid grid-cols-1 gap-3",
                style: "grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));",
                Field::Root {
                    id: "fld-username".to_string(),
                    name: "username".to_string(),
                    required: true,
                    Field::Label { "Username" }
                    Field::Control {
                        value: username(),
                        placeholder: "ada_dev",
                        on_value_change: move |v| username.set(v),
                    }
                    Field::Description { "Public handle on your profile." }
                }
                Field::Root {
                    id: "fld-workspace".to_string(),
                    name: "workspace".to_string(),
                    disabled: true,
                    Field::Label { "Workspace ID" }
                    Field::Control {
                        default_value: "ws_9f21c0".to_string(),
                        placeholder: "Auto-assigned",
                    }
                    Field::Description { "Disabled field is read-only." }
                }
            }

            Field::Root {
                id: "fld-email".to_string(),
                name: "email".to_string(),
                required: true,
                invalid: email_invalid(),
                Field::Label { "Work email" }
                Field::Control {
                    r#type: "email",
                    value: email(),
                    placeholder: "name@company.com",
                    on_value_change: move |v| email.set(v),
                }
                Field::Description { "Used for alerts and billing receipts." }
                if email_invalid() {
                    Field::Error { "Please include an '@' symbol in your email address." }
                }
            }

            div { class: "flex flex-col gap-2 border-t border-border pt-3",
                div { class: "flex items-center justify-between gap-2",
                    span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                        "force_show Error Demo"
                    }
                    button {
                        r#type: "button",
                        class: "rounded-md border border-border bg-surface px-2 py-1 text-xs font-medium text-foreground",
                        style: "cursor: pointer;",
                        onclick: move |_| show_policy_error.toggle(),
                        if show_policy_error() { "force_show: true" } else { "force_show: false" }
                    }
                }
                Field::Root {
                    id: "fld-password".to_string(),
                    name: "password".to_string(),
                    required: true,
                    invalid: password_invalid(),
                    Field::Label { "Password" }
                    Field::Control {
                        r#type: "password",
                        value: password(),
                        placeholder: "At least 8 characters",
                        on_value_change: move |v| password.set(v),
                    }
                    Field::Description { "Minimum 8 characters required ({pw_len}/8)." }
                    Field::Error {
                        force_show: show_policy_error(),
                        "Password must be at least 8 characters long."
                    }
                }
            }
        }
    }
}
