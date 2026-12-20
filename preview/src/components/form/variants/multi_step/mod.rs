use dioxus::prelude::*;
use dioxus_components::Form;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::input::Input;
use dioxus_components::label::Label;

#[component]
pub fn Demo() -> Element {
    let mut step = use_signal(|| 1u8);
    let mut org_name = use_signal(String::new);
    let mut billing_email = use_signal(String::new);
    let mut team_size = use_signal(|| "6-25");
    let mut plan = use_signal(|| "Pro");
    let mut target = use_signal(|| "Web + Desktop");
    let mut step_err = use_signal(|| None::<&'static str>);
    let mut launched = use_signal(|| false);

    let step_titles = [(1u8, "1. Account"), (2u8, "2. Team & Plan"), (3u8, "3. Review")];

    rsx! {
        div { class: "w-full max-w-lg rounded-xl border border-border bg-surface p-6 shadow-sm",
            div { class: "mb-5 flex flex-col gap-3",
                div {
                    h3 { class: "m-0 text-base font-semibold text-foreground",
                        "Multi-Step Onboarding Wizard"
                    }
                    p { class: "mt-0.5 mb-0 text-xs text-foreground-muted",
                        "Validates each step before advancing and renders a final review summary."
                    }
                }
                div { class: "grid grid-cols-3 gap-2",
                    for (idx, label) in step_titles {
                        div {
                            key: "{idx}",
                            class: if step() == idx {
                                "rounded-lg border border-[var(--dx-accent)] bg-[var(--dx-accent-soft)] px-2.5 py-1.5 text-center text-xs font-semibold text-[var(--dx-accent)]"
                            } else if step() > idx {
                                "rounded-lg border border-border bg-surface-subtle px-2.5 py-1.5 text-center text-xs font-medium text-foreground"
                            } else {
                                "rounded-lg border border-border bg-transparent px-2.5 py-1.5 text-center text-xs text-foreground-muted"
                            },
                            "{label}"
                        }
                    }
                }
            }

            if launched() {
                div { class: "flex flex-col gap-3 rounded-lg border border-border bg-surface-subtle p-4",
                    p { class: "m-0 text-sm font-semibold text-[var(--secondary-success-color)]",
                        "Workspace provisioned!"
                    }
                    p { class: "m-0 text-xs text-foreground-muted",
                        "{org_name()} is ready on the {plan()} plan ({team_size()} seats, {target()}). Confirmation sent to {billing_email()}."
                    }
                    div {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            onclick: move |_| {
                                step.set(1);
                                org_name.set(String::new());
                                billing_email.set(String::new());
                                step_err.set(None);
                                launched.set(false);
                            },
                            "Start over"
                        }
                    }
                }
            } else {
                Form::Root {
                    novalidate: true,
                    onsubmit: move |evt: FormEvent| {
                        evt.prevent_default();
                        match step() {
                            1 => {
                                if org_name().trim().len() < 2 {
                                    step_err.set(Some("Enter an organization name (2+ characters)."));
                                    return;
                                }
                                let em = billing_email();
                                if !em.contains('@') || !em.contains('.') {
                                    step_err.set(Some("Enter a valid billing email address."));
                                    return;
                                }
                                step_err.set(None);
                                step.set(2);
                            }
                            2 => {
                                step_err.set(None);
                                step.set(3);
                            }
                            _ => {
                                step_err.set(None);
                                launched.set(true);
                            }
                        }
                    },

                    if step() == 1 {
                        Form::Field { invalid: step_err().is_some() && org_name().trim().len() < 2,
                            Label { html_for: "wiz-org", "Organization name" }
                            Input {
                                id: "wiz-org",
                                placeholder: "Acme Cloud",
                                value: org_name,
                                oninput: move |e: FormEvent| {
                                    org_name.set(e.value());
                                    step_err.set(None);
                                },
                            }
                        }
                        Form::Field { invalid: step_err().is_some() && !billing_email().contains('@'),
                            Label { html_for: "wiz-email", "Billing email" }
                            Input {
                                id: "wiz-email",
                                r#type: "email",
                                placeholder: "billing@acme.dev",
                                value: billing_email,
                                oninput: move |e: FormEvent| {
                                    billing_email.set(e.value());
                                    step_err.set(None);
                                },
                            }
                        }
                    } else if step() == 2 {
                        Form::Field {
                            span { class: "text-xs font-medium text-foreground", "Team size" }
                            div { class: "grid grid-cols-4 gap-1.5",
                                for opt in ["1-5", "6-25", "26-100", "100+"] {
                                    button {
                                        key: "{opt}",
                                        r#type: "button",
                                        class: if team_size() == opt {
                                            "rounded-md border border-[var(--dx-accent)] bg-[var(--dx-accent-soft)] px-2 py-1.5 text-xs font-semibold text-[var(--dx-accent)]"
                                        } else {
                                            "rounded-md border border-border bg-surface-subtle px-2 py-1.5 text-xs text-foreground-muted hover:text-foreground"
                                        },
                                        onclick: move |_| team_size.set(opt),
                                        "{opt}"
                                    }
                                }
                            }
                        }
                        Form::Field {
                            span { class: "text-xs font-medium text-foreground", "Plan tier" }
                            div { class: "grid grid-cols-3 gap-2",
                                for (tier, price) in [("Starter", "$0/mo"), ("Pro", "$29/mo"), ("Enterprise", "Custom")] {
                                    button {
                                        key: "{tier}",
                                        r#type: "button",
                                        class: if plan() == tier {
                                            "flex flex-col items-start rounded-lg border border-[var(--dx-accent)] bg-[var(--dx-accent-soft)] p-2.5 text-left"
                                        } else {
                                            "flex flex-col items-start rounded-lg border border-border bg-surface-subtle p-2.5 text-left hover:border-border-strong"
                                        },
                                        onclick: move |_| plan.set(tier),
                                        span { class: "text-xs font-semibold text-foreground", "{tier}" }
                                        span { class: "font-mono text-[11px] text-foreground-muted", "{price}" }
                                    }
                                }
                            }
                        }
                        Form::Field {
                            span { class: "text-xs font-medium text-foreground", "Primary runtime target" }
                            div { class: "flex flex-wrap gap-1.5",
                                for rt in ["Web WASM", "Web + Desktop", "Blitz Native"] {
                                    button {
                                        key: "{rt}",
                                        r#type: "button",
                                        class: if target() == rt {
                                            "rounded-md border border-[var(--dx-accent)] bg-[var(--dx-accent-soft)] px-2.5 py-1 text-xs font-semibold text-[var(--dx-accent)]"
                                        } else {
                                            "rounded-md border border-border bg-surface-subtle px-2.5 py-1 text-xs text-foreground-muted hover:text-foreground"
                                        },
                                        onclick: move |_| target.set(rt),
                                        "{rt}"
                                    }
                                }
                            }
                        }
                    } else {
                        div { class: "flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-4 text-xs",
                            div { class: "flex justify-between",
                                span { class: "text-foreground-muted", "Organization" }
                                span { class: "font-semibold text-foreground", "{org_name()}" }
                            }
                            div { class: "flex justify-between",
                                span { class: "text-foreground-muted", "Billing email" }
                                span { class: "font-mono text-foreground", "{billing_email()}" }
                            }
                            div { class: "flex justify-between",
                                span { class: "text-foreground-muted", "Team & Plan" }
                                span { class: "font-semibold text-foreground", "{team_size()} seats · {plan()}" }
                            }
                            div { class: "flex justify-between",
                                span { class: "text-foreground-muted", "Target" }
                                span { class: "font-medium text-foreground", "{target()}" }
                            }
                        }
                    }

                    if let Some(msg) = step_err() {
                        Form::Message { error: true, "{msg}" }
                    }

                    Form::Actions {
                        if step() > 1 {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                onclick: move |_| {
                                    step_err.set(None);
                                    step.set(step() - 1);
                                },
                                "Back"
                            }
                        }
                        Button { r#type: "submit",
                            if step() < 3 { "Continue" } else { "Launch workspace" }
                        }
                    }
                }
            }
        }
    }
}
