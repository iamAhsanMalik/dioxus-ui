use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
use dioxus_components::Stepper;

#[component]
pub fn Demo() -> Element {
    let mut step = use_signal(|| 0usize);
    let mut email = use_signal(|| "ahsan@dioxus.dev".to_string());
    let mut plan = use_signal(|| "Pro Team".to_string());
    let mut workspace_name = use_signal(|| "Acme Engineering".to_string());
    let mut region = use_signal(|| "AP-Southeast".to_string());
    let mut completed = use_signal(|| false);

    let steps = [
        ("Account", "Create credentials"),
        ("Workspace", "Name your team"),
        ("Review", "Confirm details"),
    ];

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.3rem 0.65rem; border-radius: 0.5rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.75rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.3rem 0.65rem; border-radius: 0.5rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.75rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 42rem; display: flex; flex-direction: column; gap: 1.25rem;",

            // Centered horizontal Stepper (preserves 3 [data-stepper-item] and "Workspace" trigger)
            Stepper::Root {
                active_step: step(),
                on_step_change: move |next| {
                    completed.set(false);
                    step.set(next);
                },
                for (idx, (title, desc)) in steps.iter().enumerate() {
                    if idx > 0 {
                        Stepper::Separator {}
                    }
                    Stepper::Item { index: idx,
                        Stepper::Trigger {
                            Stepper::Indicator {
                                if step() > idx || completed() {
                                    "✓"
                                } else {
                                    "{idx + 1}"
                                }
                            }
                            div { class: "flex flex-col text-left",
                                Stepper::Title { "{title}" }
                                Stepper::Description { "{desc}" }
                            }
                        }
                    }
                }
            }

            // Fixed-height interactive step panel (zero CLS across step transitions)
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                style: "height: 10.5rem; display: flex; flex-direction: column; justify-content: center; gap: 0.75rem; overflow: hidden;",
                match step() {
                    0 => rsx! {
                        div { style: "display: flex; flex-direction: column; gap: 0.3rem;",
                            label {
                                r#for: "stepper-work-email",
                                class: "text-xs font-semibold text-foreground",
                                "Work Email"
                            }
                            input {
                                id: "stepper-work-email",
                                aria_label: "Work Email",
                                r#type: "email",
                                class: "w-full rounded-md border border-border bg-surface px-3 py-1.5 text-sm text-foreground",
                                value: "{email}",
                                oninput: move |evt| email.set(evt.value()),
                            }
                        }
                        div { style: "display: flex; align-items: center; gap: 0.45rem; flex-wrap: wrap;",
                            span { class: "text-xs font-semibold text-foreground", "Plan:" }
                            for option in ["Starter", "Pro Team", "Enterprise"] {
                                button {
                                    r#type: "button",
                                    style: pill_style(plan() == option),
                                    onclick: move |_| plan.set(option.to_string()),
                                    "{option}"
                                }
                            }
                        }
                    },
                    1 => rsx! {
                        div { style: "display: flex; flex-direction: column; gap: 0.3rem;",
                            label {
                                r#for: "stepper-workspace-name",
                                class: "text-xs font-semibold text-foreground",
                                "Workspace Name"
                            }
                            input {
                                id: "stepper-workspace-name",
                                aria_label: "Workspace Name",
                                r#type: "text",
                                class: "w-full rounded-md border border-border bg-surface px-3 py-1.5 text-sm text-foreground",
                                value: "{workspace_name}",
                                oninput: move |evt| workspace_name.set(evt.value()),
                            }
                        }
                        div { style: "display: flex; align-items: center; gap: 0.45rem; flex-wrap: wrap;",
                            span { class: "text-xs font-semibold text-foreground", "Region:" }
                            for r in ["US-East", "EU-West", "AP-Southeast"] {
                                button {
                                    r#type: "button",
                                    style: pill_style(region() == r),
                                    onclick: move |_| region.set(r.to_string()),
                                    "{r}"
                                }
                            }
                        }
                    },
                    _ => rsx! {
                        div { style: "display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 0.65rem;",
                            div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                                span { class: "text-xs text-foreground-muted", "Account Email" }
                                span { class: "text-xs font-semibold text-foreground", "{email}" }
                            }
                            div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                                span { class: "text-xs text-foreground-muted", "Selected Plan" }
                                span { class: "text-xs font-semibold text-foreground", "{plan}" }
                            }
                            div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                                span { class: "text-xs text-foreground-muted", "Workspace" }
                                span { class: "text-xs font-semibold text-foreground", "{workspace_name}" }
                            }
                            div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                                span { class: "text-xs text-foreground-muted", "Primary Region" }
                                span { class: "text-xs font-semibold text-foreground", "{region}" }
                            }
                        }
                        if completed() {
                            span {
                                class: "text-xs font-semibold",
                                style: "color: #10b981;",
                                "✓ Workspace provisioned and ready."
                            }
                        }
                    },
                }
            }

            // Footer with Playwright anchor [data-stepper-demo-step]
            div {
                class: "border-t border-border pt-3",
                style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                p {
                    class: "m-0 font-mono text-xs tabular-nums text-foreground-muted",
                    "data-stepper-demo-step": "{step()}",
                    "Current step: {step() + 1} — {steps[step()].0}"
                }
                div { style: "display: flex; align-items: center; gap: 0.5rem;",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        disabled: step() == 0,
                        onclick: move |_| {
                            if step() > 0 {
                                completed.set(false);
                                step.set(step() - 1);
                            }
                        },
                        "Back"
                    }
                    if step() + 1 < steps.len() {
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            onclick: move |_| step.set(step() + 1),
                            "Next"
                        }
                    } else {
                        Button {
                            variant: ButtonVariant::Primary,
                            size: ButtonSize::Sm,
                            onclick: move |_| completed.set(true),
                            if completed() { "Provisioned ✓" } else { "Launch Workspace" }
                        }
                    }
                }
            }
        }
    }
}
