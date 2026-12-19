use dioxus::prelude::*;
use dioxus_components::ColorPicker;
use dioxus_components::color_picker::ColorPicker;
use dioxus_primitives::ColorPicker::Color;
use palette::{encoding, Hsv, IntoColor};

#[component]
pub fn Demo() -> Element {
    let mut color = use_signal(|| -> Hsv<encoding::Srgb, f64> {
        Color::new(155, 128, 255).into_format::<f64>().into_color()
    });

    rsx! {
        div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex w-full items-center justify-between gap-2",
                span { class: "text-sm font-semibold text-foreground", "Brand Accent" }
                span { class: "text-xs text-foreground-subtle", "HSV / sRGB" }
            }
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
