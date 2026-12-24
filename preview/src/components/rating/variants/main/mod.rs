use dioxus::prelude::*;
use dioxus_components::Rating;

#[component]
pub fn Demo() -> Element {
    let mut value = use_signal(|| 3.0_f64);

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            Rating::Root {
                value: value(),
                on_value_change: move |v| value.set(v),
                Rating::Item { value: 1.0 }
                Rating::Item { value: 2.0 }
                Rating::Item { value: 3.0 }
                Rating::Item { value: 4.0 }
                Rating::Item { value: 5.0 }
            }
            p {
                class: "m-0 h-5 font-mono text-xs tabular-nums text-foreground-muted",
                "data-rating-demo-value": "{value()}",
                "Rating: {value()}"
            }
        }
    }
}
