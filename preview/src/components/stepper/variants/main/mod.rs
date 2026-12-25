use dioxus::prelude::*;
use dioxus_components::button::{Button, ButtonSize, ButtonVariant};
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
        div { class: "flex w-full max-w-2xl flex-col gap-5",
            Stepper::Root {
                active_step: step(),
                on_step_change: move |next| step.set(next),
                for (idx , (title , desc)) in steps.iter().enumerate() {
                    if idx > 0 {
                        Stepper::Separator {}
                    }
                    Stepper::Item { index: idx,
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
            div { class: "flex flex-wrap items-center justify-between gap-2 border-t border-border pt-3",
                p {
                    class: "m-0 font-mono text-xs tabular-nums text-foreground-muted",
                    "data-stepper-demo-step": "{step()}",
                    "Current step: {step() + 1} — {steps[step()].0}"
                }
                div { class: "flex items-center gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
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
                        size: ButtonSize::Sm,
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
