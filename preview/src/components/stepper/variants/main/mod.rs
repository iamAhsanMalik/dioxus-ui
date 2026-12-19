use dioxus::prelude::*;
use dioxus_components::Stepper;
use dioxus_components::stepper::Stepper;

#[component]
pub fn Demo() -> Element {
    let mut step = use_signal(|| 0usize);

    rsx! {
        div { class: "flex w-full max-w-xl flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            Stepper::Root {
                active_step: step(),
                on_step_change: move |next| step.set(next),
                Stepper::Item {
                    index: 0,
                    Stepper::Trigger {
                        Stepper::Indicator {}
                        Stepper::Title { "Account" }
                        Stepper::Description { "Create credentials" }
                    }
                }
                Stepper::Separator {}
                Stepper::Item {
                    index: 1,
                    Stepper::Trigger {
                        Stepper::Indicator {}
                        Stepper::Title { "Workspace" }
                        Stepper::Description { "Name your team" }
                    }
                }
                Stepper::Separator {}
                Stepper::Item {
                    index: 2,
                    Stepper::Trigger {
                        Stepper::Indicator {}
                        Stepper::Title { "Review" }
                        Stepper::Description { "Confirm details" }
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
