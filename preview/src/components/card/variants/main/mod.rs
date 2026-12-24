use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::Card;
use dioxus_components::input::Input;
use dioxus_components::label::Label;

#[component]
pub fn Demo() -> Element {
    let mut email = use_signal(String::new);
    let mut status = use_signal(|| None::<String>);

    rsx! {
        Card::Root { class: "w-full max-w-sm shadow-sm",
            Card::Header {
                Card::Title { "Sign in to Dioxus Cloud" }
                Card::Description { "Enter your workspace email to continue." }
                Card::Action {
                    Button { variant: ButtonVariant::Ghost, "Sign Up" }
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
                        status.set(Some(format!("Signed in as {target}")));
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
                            a {
                                href: "#",
                                class: "text-xs text-foreground-muted underline underline-offset-4 hover:text-foreground",
                                "Forgot password?"
                            }
                        }
                        Input {
                            id: "password",
                            r#type: "password",
                            placeholder: "••••••••",
                        }
                    }
                }
                div { class: "mt-3 flex min-h-8 items-center",
                    if let Some(msg) = status() {
                        p { class: "m-0 w-full rounded-md border border-border bg-surface-subtle px-3 py-1.5 text-xs text-foreground-muted",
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
                Button { r#type: "submit", form: "login-form", class: "w-full", "Login" }
                Button { variant: ButtonVariant::Outline, class: "w-full", "Continue with GitHub" }
            }
        }
    }
}
