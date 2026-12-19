use dioxus_components::stepper::{
    Stepper, StepperDescription, StepperIndicator, StepperItem, StepperSeparator, StepperTitle,
    StepperTrigger,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut step = use_signal(|| 0usize);

    rsx! {
        div { style: "width: 100%; max-width: 34rem; display: flex; flex-direction: column; gap: 0.75rem;",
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
            p { "data-stepper-demo-step": "{step()}", "Current step: {step() + 1}" }
        }
    }
}
