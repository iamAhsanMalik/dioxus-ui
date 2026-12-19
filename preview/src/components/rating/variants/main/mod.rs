use dioxus_components::rating::{Rating, RatingItem};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut value = use_signal(|| 3.0_f64);

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
            Rating {
                value: value(),
                on_value_change: move |v| value.set(v),
                RatingItem { value: 1.0 }
                RatingItem { value: 2.0 }
                RatingItem { value: 3.0 }
                RatingItem { value: 4.0 }
                RatingItem { value: 5.0 }
            }
            p { "data-rating-demo-value": "{value()}", "Rating: {value()}" }
        }
    }
}
