use dioxus::prelude::*;
use dioxus_components::rating::{Rating, RatingItem};

#[component]
pub fn Demo() -> Element {
    let mut value = use_signal(|| 3.0_f64);

    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-semibold text-foreground", "Rate your experience" }
                span { class: "text-xs text-foreground-subtle",
                    "Click a star or use Left/Right arrow keys."
                }
            }
            Rating {
                value: value(),
                on_value_change: move |v| value.set(v),
                RatingItem { value: 1.0 }
                RatingItem { value: 2.0 }
                RatingItem { value: 3.0 }
                RatingItem { value: 4.0 }
                RatingItem { value: 5.0 }
            }
            p {
                class: "m-0 text-xs font-medium text-foreground-muted",
                "data-rating-demo-value": "{value()}",
                "Rating: {value()}"
            }
        }
    }
}
