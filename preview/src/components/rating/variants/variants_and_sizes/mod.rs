use dioxus::prelude::*;
use dioxus_components::rating::*;

#[component]
pub fn Demo() -> Element {
    let mut score = use_signal(|| 4.0f64);

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.9rem; align-items: flex-start;",
            for (label, variant, size, val) in [
                ("Warning (Sm)", RatingVariant::Warning, RatingSize::Sm, 4.0),
                ("Primary (Md)", RatingVariant::Primary, RatingSize::Md, 5.0),
                ("Success (Lg)", RatingVariant::Success, RatingSize::Lg, 3.0),
            ] {
                div { style: "display: flex; align-items: center; gap: 0.85rem;",
                    span { style: "width: 6.5rem; font-size: 0.78rem; color: var(--secondary-color-5);", "{label}" }
                    Rating { default_value: val, variant, size,
                        for i in 1..=5 {
                            RatingItem { value: i as f64 }
                        }
                    }
                }
            }
            div { style: "display: flex; align-items: center; gap: 0.85rem;",
                span { style: "width: 6.5rem; font-size: 0.78rem; color: var(--secondary-color-5);", "Clearable ({score:.0}/5)" }
                Rating {
                    value: score(),
                    on_value_change: move |v| score.set(v),
                    allow_clear: true,
                    variant: RatingVariant::Danger,
                    for i in 1..=5 {
                        RatingItem { value: i as f64 }
                    }
                }
            }
        }
    }
}
