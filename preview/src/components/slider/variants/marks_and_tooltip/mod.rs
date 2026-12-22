use dioxus::prelude::*;
use dioxus_components::slider::*;

#[component]
pub fn Demo() -> Element {
    let mut quality = use_signal(|| 75.0f64);

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.5rem; width: 100%; max-width: 28rem; padding-top: 1.25rem;",
            Slider {
                value: quality(),
                on_value_change: move |v| quality.set(v),
                min: 0.0,
                max: 100.0,
                step: 25.0,
                buffered: 90.0,
                tooltip: SliderTooltip::Always,
                label: Some("Compression Quality".to_string()),
                marks: vec![
                    SliderMark { value: 0.0, label: Some("0%".to_string()) },
                    SliderMark { value: 25.0, label: Some("25%".to_string()) },
                    SliderMark { value: 50.0, label: Some("50%".to_string()) },
                    SliderMark { value: 75.0, label: Some("75%".to_string()) },
                    SliderMark { value: 100.0, label: Some("100%".to_string()) },
                ],
            }
        }
    }
}
