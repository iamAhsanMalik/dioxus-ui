use dioxus::prelude::*;
use dioxus_components::ColorPicker;
use dioxus_primitives::ColorPicker::Color;
use palette::{encoding, Hsv, IntoColor};

#[component]
pub fn Demo() -> Element {
    let mut color = use_signal(|| -> Hsv<encoding::Srgb, f64> {
        Color::new(155, 128, 255).into_format::<f64>().into_color()
    });

    rsx! {
        div { class: "flex min-h-72 flex-col items-center justify-start pt-4",
            ColorPicker::Picker {
                label: "Pick a color",
                color: color(),
                on_color_change: move |c| {
                    color.set(c);
                },
            }
        }
    }
}
