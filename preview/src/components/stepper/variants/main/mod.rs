use dioxus::prelude::*;
use dioxus_components::stepper::{
    Stepper, StepperDescription, StepperIndicator, StepperItem, StepperSeparator, StepperTitle,
    StepperTrigger,
};

#[component]
pub fn Demo() -> Element {
    let mut step = use_signal(|| 0usize);

    rsx! {
        div { class: "flex w-full max-w-xl flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            Stepper {
                active_step: step(),
                on_step_change: move |next| step.set(next),
                StepperItem {
                    index: 0,
                    StepperTrigger {
                        StepperIndicator {}
                        StepperTitle { "Account" }
                        StepperDescription { "Create credentials" }
                    }
                }
                StepperSeparator {}
                StepperItem {
                    index: 1,
                    StepperTrigger {
                        StepperIndicator {}
                        StepperTitle { "Workspace" }
                        StepperDescription { "Name your team" }
                    }
                }
                StepperSeparator {}
                StepperItem {
                    index: 2,
                    StepperTrigger {
                        StepperIndicator {}
                        StepperTitle { "Review" }
                        StepperDescription { "Confirm details" }
                    }
                }
            }
            p {
                class: "m-0 rounded-lg border border-border bg-surface px-3 py-2 text-xs font-medium text-foreground-muted",
                "data-stepper-demo-step": "{step()}",
                "Current step: {step() + 1}"
            }
        }
    }
}
