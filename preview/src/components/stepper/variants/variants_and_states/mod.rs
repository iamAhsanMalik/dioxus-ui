use dioxus::prelude::*;
use dioxus_components::stepper::*;

#[component]
pub fn Demo() -> Element {
    let mut active = use_signal(|| 1usize);

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.4rem; width: 100%; max-width: 34rem;",
            Stepper {
                active_step: active(),
                on_step_change: move |s| active.set(s),
                variant: StepperVariant::Outline,
                size: StepperSize::Md,
                StepperItem { index: 0usize,
                    StepperTrigger {
                        StepperIndicator { completed: true, "1" }
                        StepperTitle { "Workspace" }
                        StepperDescription { "Claim subdomain" }
                    }
                    StepperSeparator {}
                }
                StepperItem { index: 1usize,
                    StepperTrigger {
                        StepperIndicator { loading: active() == 1, "2" }
                        StepperTitle { "Theme" }
                        StepperDescription { "Declarative CSS" }
                    }
                    StepperSeparator {}
                }
                StepperItem { index: 2usize,
                    StepperTrigger {
                        StepperIndicator { error: active() == 2, "3" }
                        StepperTitle { "Publish" }
                        StepperDescription { "Zero-JS Edge" }
                    }
                }
            }
        }
    }
}
