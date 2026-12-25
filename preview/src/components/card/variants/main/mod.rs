use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::input::Input;
use dioxus_components::label::Label;
use dioxus_components::Card;

#[component]
pub fn Demo() -> Element {
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut status = use_signal(|| None::<String>);
    let mut signup_mode = use_signal(|| false);

    rsx! {
        // Preserves all 6 Playwright card.spec.ts data-slot anchors, #email, "Login", and "Signed in as ..."
        Card::Root { class: "w-full max-w-sm shadow-sm",
            Card::Header {
                Card::Title {
                    if signup_mode() {
                        "Create Dioxus Cloud account"
                    } else {
                        "Sign in to Dioxus Cloud"
                    }
                }
                Card::Description {
                    if signup_mode() {
                        "Start deploying fullstack Rust apps in seconds."
                    } else {
                        "Enter your workspace email to continue."
                    }
                }
                Card::Action {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| {
                            signup_mode.toggle();
                            status.set(None);
                        },
                        if signup_mode() { "Sign In" } else { "Sign Up" }
                    }
                }
            }
            Card::Content {
                form {
                    id: "login-form",
                    class: "flex flex-col gap-4",
                    onsubmit: move |evt: FormEvent| {
                        evt.prevent_default();
                        let target = if email().trim().is_empty() {
                            "m@example.com".to_string()
                        } else {
                            email()
                        };
                        if signup_mode() {
                            status.set(Some(format!("Account created for {target}")));
                        } else {
                            status.set(Some(format!("Signed in as {target}")));
                        }
                    },
                    div { class: "grid gap-1.5",
                        Label { html_for: "email", "Email" }
                        Input {
                            id: "email",
                            r#type: "email",
                            placeholder: "m@example.com",
                            value: email(),
                            oninput: move |evt: FormEvent| email.set(evt.value()),
                        }
                    }
                    div { class: "grid gap-1.5",
                        div { class: "flex items-center justify-between",
                            Label { html_for: "password", "Password" }
                            button {
                                r#type: "button",
                                class: "cursor-pointer border-none bg-transparent p-0 text-xs text-foreground-muted underline underline-offset-4 hover:text-foreground",
                                onclick: move |_| {
                                    status.set(Some("Password reset link sent to your inbox.".to_string()));
                                },
                                "Forgot password?"
                            }
                        }
                        Input {
                            id: "password",
                            r#type: "password",
                            placeholder: "••••••••",
                            value: password(),
                            oninput: move |evt: FormEvent| password.set(evt.value()),
                        }
                    }
                }
                div { class: "mt-3 flex min-h-8 items-center",
                    if let Some(msg) = status() {
                        p { class: "m-0 w-full rounded-md border border-border bg-surface-subtle px-3 py-1.5 text-xs font-medium text-foreground",
                            "{msg}"
                        }
                    } else {
                        p { class: "m-0 text-xs text-foreground-subtle",
                            "Use your work email or sign in with GitHub."
                        }
                    }
                }
            }
            Card::Footer { class: "flex-col gap-2",
                Button { r#type: "submit", form: "login-form", class: "w-full",
                    if signup_mode() { "Create account" } else { "Login" }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    class: "w-full",
                    onclick: move |_| status.set(Some("Authenticated via GitHub OAuth.".to_string())),
                    "Continue with GitHub"
                }
            }
        }
    }
}
