use dioxus::prelude::*;
use dioxus_components::ColorPicker;
use dioxus_primitives::ColorPicker::Color;
use palette::{encoding, FromColor, Hsv, IntoColor, Srgb};

fn hsv_from_rgb(r: u8, g: u8, b: u8) -> Hsv<encoding::Srgb, f64> {
    Color::new(r, g, b).into_format::<f64>().into_color()
}

fn hex_from_hsv(hsv: Hsv<encoding::Srgb, f64>) -> String {
    let rgb: Color = Srgb::<f64>::from_color(hsv).into_format();
    format!("#{rgb:X}")
}

#[component]
pub fn Demo() -> Element {
    let mut color = use_signal(|| hsv_from_rgb(99, 102, 241));
    let mut open = use_signal(|| Some(false));

    let swatches = vec![
        "#6366F1".to_string(),
        "#10B981".to_string(),
        "#F59E0B".to_string(),
        "#EF4444".to_string(),
        "#3B82F6".to_string(),
        "#EC4899".to_string(),
    ];

    let hex = hex_from_hsv(color());
    let hue = color().hue.into_positive_degrees();
    let sat = color().saturation * 100.0;
    let val = color().value * 100.0;

    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",
            style: "min-height: 360px;",
            div { class: "flex items-center justify-between gap-2",
                span { class: "text-sm font-semibold text-foreground", "Swatches & Controlled Picker" }
                span { class: "font-mono text-xs text-foreground-muted", "{hex}" }
            }

            div { class: "flex flex-wrap items-center gap-2",
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface px-2 py-1 text-xs font-medium text-foreground",
                    style: "cursor: pointer;",
                    onclick: move |_| color.set(hsv_from_rgb(99, 102, 241)),
                    "Indigo"
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface px-2 py-1 text-xs font-medium text-foreground",
                    style: "cursor: pointer;",
                    onclick: move |_| color.set(hsv_from_rgb(16, 185, 129)),
                    "Emerald"
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface px-2 py-1 text-xs font-medium text-foreground",
                    style: "cursor: pointer;",
                    onclick: move |_| color.set(hsv_from_rgb(244, 63, 94)),
                    "Rose"
                }
                button {
                    r#type: "button",
                    class: "rounded-md border border-border bg-surface px-2 py-1 text-xs font-medium text-foreground",
                    style: "cursor: pointer;",
                    onclick: move |_| open.set(Some(!open().unwrap_or(false))),
                    if open().unwrap_or(false) { "Close Popover" } else { "Open Popover" }
                }
            }

            div { class: "flex flex-wrap items-center gap-3",
                ColorPicker::Picker {
                    label: "Theme accent".to_string(),
                    color: color(),
                    on_color_change: move |c| color.set(c),
                    swatches,
                    open,
                    on_open_change: move |next| open.set(Some(next)),
                }
                ColorPicker::Picker {
                    label: "Disabled".to_string(),
                    color: hsv_from_rgb(148, 163, 184),
                    disabled: true,
                    open: None,
                }
            }

            div {
                class: "flex items-center gap-3 rounded-lg border border-border bg-surface p-3",
                div {
                    style: "width: 2.5rem; height: 2.5rem; border-radius: 0.5rem; border: 1px solid rgba(0,0,0,0.12); background-color: {hex}; flex-shrink: 0;",
                }
                div { class: "flex flex-col gap-1",
                    span { class: "font-mono text-xs font-semibold text-foreground", "HEX: {hex}" }
                    span { class: "font-mono text-xs text-foreground-subtle",
                        "HSV: {hue:.0}° · {sat:.0}% · {val:.0}%"
                    }
                }
            }
        }
    }
}
