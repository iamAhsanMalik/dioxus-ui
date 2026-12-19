use dioxus::prelude::*;
use dioxus_components::switch::{Styles, Switch};

#[component]
pub fn Demo() -> Element {
    let mut checked = use_signal(|| false);

    rsx! {
        div { class: "flex w-full max-w-sm items-center justify-between gap-4 rounded-xl border border-border bg-surface-subtle p-4",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-medium text-foreground", "Automatic deployments" }
                span { class: "text-xs text-foreground-subtle",
                    if checked() { "Enabled on every push to main" } else { "Manual deploys only" }
                }
            }
            div { class: Styles::dx_switch_example,
                Switch {
                    checked: checked(),
                    aria_label: "Switch Demo",
                    on_checked_change: move |new_checked| {
                        checked.set(new_checked);
                    },
                }
            }
        }
    }
}
