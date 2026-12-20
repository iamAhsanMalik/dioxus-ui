use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonVariant};
use dioxus_components::Stepper;

#[component]
pub fn Demo() -> Element {
    let mut step = use_signal(|| 0usize);
    let steps = [
        ("Account", "Create credentials"),
        ("Workspace", "Name your team"),
        ("Review", "Confirm details"),
    ];

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            Stepper::Root {
                active_step: step(),
                on_step_change: move |next| step.set(next),
                for (idx, (title, desc)) in steps.iter().enumerate() {
                    if idx > 0 {
                        Stepper::Separator {}
                    }
                    Stepper::Item {
                        index: idx,
                        Stepper::Trigger {
                            Stepper::Indicator {
                                if step() > idx {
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
            div { class: "flex flex-wrap items-center justify-between gap-2 rounded-lg border border-border bg-surface px-3.5 py-2.5",
                p {
                    class: "m-0 text-xs font-medium text-foreground-muted",
                    "data-stepper-demo-step": "{step()}",
                    "Current step: {step() + 1} — {steps[step()].0}"
                }
                div { class: "flex items-center gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        disabled: step() == 0,
                        onclick: move |_| {
                            if step() > 0 {
                                step.set(step() - 1);
                            }
                        },
                        "Back"
                    }
                    Button {
                        variant: ButtonVariant::Primary,
                        disabled: step() + 1 >= steps.len(),
                        onclick: move |_| {
                            if step() + 1 < steps.len() {
                                step.set(step() + 1);
                            }
                        },
                        "Next"
                    }
                }
            }
        }
    }
}
