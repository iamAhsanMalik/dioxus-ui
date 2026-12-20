use dioxus::prelude::*;
use dioxus_components::Form;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::checkbox::Checkbox;
use dioxus_components::input::Input;
use dioxus_components::label::Label;
use dioxus_primitives::Checkbox::CheckboxState;

fn password_strength(pw: &str) -> (u8, &'static str) {
    let mut score = 0u8;
    if pw.len() >= 8 {
        score += 1;
    }
    if pw.chars().any(|c| c.is_ascii_uppercase()) && pw.chars().any(|c| c.is_ascii_lowercase()) {
        score += 1;
    }
    if pw.chars().any(|c| c.is_ascii_digit()) {
        score += 1;
    }
    let label = match score {
        0 => "Too short",
        1 => "Weak",
        2 => "Fair",
        _ => "Strong",
    };
    (score, label)
}

#[component]
pub fn Demo() -> Element {
    let mut signup_mode = use_signal(|| true);
    let mut full_name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm = use_signal(String::new);
    let mut accepted_terms = use_signal(|| false);

    let mut name_err = use_signal(|| None::<&'static str>);
    let mut email_err = use_signal(|| None::<&'static str>);
    let mut pw_err = use_signal(|| None::<&'static str>);
    let mut confirm_err = use_signal(|| None::<&'static str>);
    let mut terms_err = use_signal(|| None::<&'static str>);
    let mut status_msg = use_signal(|| None::<String>);

    let (pw_score, pw_label) = password_strength(&password());

    rsx! {
        div { class: "w-full max-w-md rounded-xl border border-border bg-surface p-6 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-2",
                div {
                    h3 { class: "m-0 text-base font-semibold text-foreground",
                        if signup_mode() { "Create your account" } else { "Sign in to Dioxus Ui" }
                    }
                    p { class: "mt-0.5 mb-0 text-xs text-foreground-muted",
                        if signup_mode() {
                            "Multi-rule client validation with accessible error alerts."
                        } else {
                            "Enter your workspace credentials to continue."
                        }
                    }
                }
                div { class: "inline-flex rounded-lg border border-border bg-surface-subtle p-0.5 text-xs",
                    button {
                        r#type: "button",
                        class: if signup_mode() { "rounded-md bg-surface px-2.5 py-1 font-semibold text-foreground shadow-xs" } else { "rounded-md px-2.5 py-1 text-foreground-muted hover:text-foreground" },
                        onclick: move |_| {
                            signup_mode.set(true);
                            status_msg.set(None);
                        },
                        "Sign up"
                    }
                    button {
                        r#type: "button",
                        class: if !signup_mode() { "rounded-md bg-surface px-2.5 py-1 font-semibold text-foreground shadow-xs" } else { "rounded-md px-2.5 py-1 text-foreground-muted hover:text-foreground" },
                        onclick: move |_| {
                            signup_mode.set(false);
                            name_err.set(None);
                            confirm_err.set(None);
                            terms_err.set(None);
                            status_msg.set(None);
                        },
                        "Sign in"
                    }
                }
            }

            Form::Root {
                novalidate: true,
                onsubmit: move |evt: FormEvent| {
                    evt.prevent_default();
                    let mut ok = true;

                    if signup_mode() {
                        if full_name().trim().len() < 2 {
                            name_err.set(Some("Enter your full name (at least 2 characters)."));
                            ok = false;
                        } else {
                            name_err.set(None);
                        }
                    }

                    let em = email().trim().to_string();
                    if !em.contains('@') || !em.contains('.') {
                        email_err.set(Some("Enter a valid email address (e.g. ahsan@dioxus.dev)."));
                        ok = false;
                    } else {
                        email_err.set(None);
                    }

                    let pw = password();
                    if signup_mode() {
                        let (score, _) = password_strength(&pw);
                        if score < 3 {
                            pw_err.set(Some("Use 8+ chars with upper/lowercase letters and a number."));
                            ok = false;
                        } else {
                            pw_err.set(None);
                        }
                        if confirm() != pw {
                            confirm_err.set(Some("Passwords do not match."));
                            ok = false;
                        } else {
                            confirm_err.set(None);
                        }
                        if !accepted_terms() {
                            terms_err.set(Some("You must accept the Terms of Service."));
                            ok = false;
                        } else {
                            terms_err.set(None);
                        }
                    } else if pw.is_empty() {
                        pw_err.set(Some("Password is required."));
                        ok = false;
                    } else {
                        pw_err.set(None);
                    }

                    if ok {
                        if signup_mode() {
                            status_msg.set(Some(format!(
                                "Account created for {} ({em}).",
                                full_name().trim()
                            )));
                        } else {
                            status_msg.set(Some(format!("Signed in as {em}.")));
                        }
                    } else {
                        status_msg.set(None);
                    }
                },

                if signup_mode() {
                    Form::Field { invalid: name_err().is_some(),
                        Label { html_for: "auth-name", "Full name" }
                        Input {
                            id: "auth-name",
                            placeholder: "Muhammad Ahsan",
                            value: full_name,
                            oninput: move |e: FormEvent| {
                                full_name.set(e.value());
                                name_err.set(None);
                            },
                        }
                        if let Some(msg) = name_err() {
                            Form::Message { error: true, "{msg}" }
                        }
                    }
                }

                Form::Field { invalid: email_err().is_some(),
                    Label { html_for: "auth-email", "Email address" }
                    Input {
                        id: "auth-email",
                        r#type: "email",
                        placeholder: "you@company.com",
                        value: email,
                        oninput: move |e: FormEvent| {
                            email.set(e.value());
                            email_err.set(None);
                        },
                    }
                    if let Some(msg) = email_err() {
                        Form::Message { error: true, "{msg}" }
                    }
                }

                Form::Field { invalid: pw_err().is_some(),
                    div { class: "flex items-center justify-between",
                        Label { html_for: "auth-password", "Password" }
                        if signup_mode() && !password().is_empty() {
                            span { class: "font-mono text-[11px] text-foreground-muted", "{pw_label}" }
                        }
                    }
                    Input {
                        id: "auth-password",
                        r#type: "password",
                        placeholder: "••••••••",
                        value: password,
                        oninput: move |e: FormEvent| {
                            password.set(e.value());
                            pw_err.set(None);
                        },
                    }
                    if signup_mode() {
                        div { class: "mt-1 grid grid-cols-3 gap-1.5",
                            for bar in 1..=3u8 {
                                div {
                                    key: "{bar}",
                                    class: if pw_score >= bar {
                                        if pw_score == 3 {
                                            "h-1 rounded-full bg-[var(--secondary-success-color)]"
                                        } else {
                                            "h-1 rounded-full bg-[var(--dx-accent)]"
                                        }
                                    } else {
                                        "h-1 rounded-full bg-surface-subtle"
                                    },
                                }
                            }
                        }
                    }
                    if let Some(msg) = pw_err() {
                        Form::Message { error: true, "{msg}" }
                    }
                }

                if signup_mode() {
                    Form::Field { invalid: confirm_err().is_some(),
                        Label { html_for: "auth-confirm", "Confirm password" }
                        Input {
                            id: "auth-confirm",
                            r#type: "password",
                            placeholder: "Repeat password",
                            value: confirm,
                            oninput: move |e: FormEvent| {
                                confirm.set(e.value());
                                confirm_err.set(None);
                            },
                        }
                        if let Some(msg) = confirm_err() {
                            Form::Message { error: true, "{msg}" }
                        }
                    }

                    Form::Field { invalid: terms_err().is_some(),
                        div { class: "flex items-start gap-2.5 pt-1",
                            Checkbox {
                                name: "auth-terms",
                                aria_label: "Accept Terms of Service",
                                checked: if accepted_terms() { CheckboxState::Checked } else { CheckboxState::Unchecked },
                                on_checked_change: move |state: CheckboxState| {
                                    accepted_terms.set(state == CheckboxState::Checked);
                                    terms_err.set(None);
                                },
                            }
                            span { class: "text-xs leading-relaxed text-foreground-muted",
                                "I agree to the Terms of Service and Privacy Policy."
                            }
                        }
                        if let Some(msg) = terms_err() {
                            Form::Message { error: true, "{msg}" }
                        }
                    }
                }

                Form::Actions {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| {
                            full_name.set(String::new());
                            email.set(String::new());
                            password.set(String::new());
                            confirm.set(String::new());
                            accepted_terms.set(false);
                            name_err.set(None);
                            email_err.set(None);
                            pw_err.set(None);
                            confirm_err.set(None);
                            terms_err.set(None);
                            status_msg.set(None);
                        },
                        "Clear"
                    }
                    Button { r#type: "submit",
                        if signup_mode() { "Create account" } else { "Sign in" }
                    }
                }

                if let Some(msg) = status_msg() {
                    p {
                        class: "m-0 rounded-lg border border-border bg-surface-subtle px-3 py-2 text-xs font-medium text-[var(--secondary-success-color)]",
                        role: "status",
                        "{msg}"
                    }
                }
            }
        }
    }
}
