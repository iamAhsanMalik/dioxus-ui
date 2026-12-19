use dioxus::prelude::*;
use dioxus_components::Slider;
use dioxus_components::slider::Slider;

#[component]
pub fn Demo() -> Element {
    let mut current_value = use_signal(|| 50.0);

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex items-center justify-between gap-2",
                div { class: "flex flex-col gap-0.5",
                    span { class: "text-sm font-semibold text-foreground", "Playback Volume" }
                    span { class: "text-xs text-foreground-subtle", "Drag or use Arrow keys to adjust" }
                }
                span { class: "rounded-md border border-border bg-surface px-2.5 py-1 text-sm font-semibold tabular-nums text-foreground",
                    "{current_value:.0}%"
                }
            }
            div { class: "flex justify-center py-1",
                Slider::Root {
                    label: "Demo Slider",
                    horizontal: true,
                    min: 0.0,
                    max: 100.0,
                    step: 1.0,
                    default_value: 50.0,
                    on_value_change: move |value: f64| {
                        current_value.set(value);
                    },
                }
            }
        }
    }
}
