use dioxus::prelude::*;
use dioxus_components::spinner::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.1rem; align-items: flex-start;",
            for (label, variant) in [
                ("Ring", SpinnerVariant::Ring),
                ("Dots", SpinnerVariant::Dots),
                ("Bars", SpinnerVariant::Bars),
            ] {
                div { style: "display: flex; align-items: center; gap: 1.25rem;",
                    span { style: "width: 3.5rem; font-size: 0.78rem; color: var(--secondary-color-5);", "{label}" }
                    Spinner { variant, size: SpinnerSize::Sm, label: format!("{label} small") }
                    Spinner { variant, size: SpinnerSize::Md, label: format!("{label} medium") }
                    Spinner { variant, size: SpinnerSize::Lg, label: format!("{label} large") }
                }
            }
        }
    }
}
