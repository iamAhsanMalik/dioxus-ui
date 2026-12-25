use dioxus::prelude::*;
use dioxus_components::ColorPicker;
use dioxus_primitives::ColorPicker::Color;
use palette::{encoding, Hsv, IntoColor, Srgb};

const PRESETS: &[(&str, u8, u8, u8)] = &[
    ("Indigo", 99, 102, 241),
    ("Violet", 155, 128, 255),
    ("Emerald", 16, 185, 129),
    ("Amber", 245, 158, 11),
    ("Rose", 244, 63, 94),
    ("Cyan", 6, 182, 212),
];

#[component]
pub fn Demo() -> Element {
    let mut color = use_signal(|| -> Hsv<encoding::Srgb, f64> {
        Color::new(155, 128, 255).into_format::<f64>().into_color()
    });

    let srgb: Srgb<f64> = color().into_color();
    let r = (srgb.red.clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (srgb.green.clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (srgb.blue.clamp(0.0, 1.0) * 255.0).round() as u8;
    let hex = format!("#{r:02X}{g:02X}{b:02X}");

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 44rem; display: grid; grid-template-columns: repeat(auto-fit, minmax(15.5rem, 1fr)); gap: 1.25rem; align-items: start;",

            // Left: Interactive ColorPicker
            div { style: "display: flex; flex-direction: column; align-items: center; gap: 0.75rem;",
                ColorPicker::Picker {
                    label: "Brand Accent",
                    color: color(),
                    on_color_change: move |c| color.set(c),
                }
            }

            // Right: Live Token Inspector & UI Preview
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                style: "display: flex; flex-direction: column; gap: 1rem;",

                div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem;",
                    div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                        span { class: "text-sm font-semibold text-foreground", "Accent Token" }
                        span { class: "font-mono text-xs text-foreground-muted",
                            "rgb({r}, {g}, {b})"
                        }
                    }
                    div { style: "display: flex; align-items: center; gap: 0.5rem;",
                        span {
                            style: "width: 1.5rem; height: 1.5rem; border-radius: 0.4rem; border: 1px solid var(--border, #334155); background: {hex};",
                        }
                        span { class: "font-mono text-xs font-semibold text-foreground", "{hex}" }
                    }
                }

                // Quick Brand Presets
                div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                    span { class: "text-xs font-semibold text-foreground", "Quick Swatches" }
                    div { style: "display: flex; flex-wrap: wrap; gap: 0.45rem;",
                        for (name, pr, pg, pb) in PRESETS.iter().copied() {
                            button {
                                r#type: "button",
                                title: "{name}",
                                aria_label: "Select {name} preset",
                                style: "display: inline-flex; align-items: center; gap: 0.35rem; padding: 0.25rem 0.55rem; border-radius: 9999px; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; cursor: pointer;",
                                onclick: move |_| {
                                    let next: Hsv<encoding::Srgb, f64> =
                                        Color::new(pr, pg, pb).into_format::<f64>().into_color();
                                    color.set(next);
                                },
                                span {
                                    style: "width: 0.7rem; height: 0.7rem; border-radius: 9999px; background: rgb({pr}, {pg}, {pb});",
                                }
                                "{name}"
                            }
                        }
                    }
                }

                // Live UI Component Preview using picked accent
                div {
                    class: "rounded-md border border-border bg-surface p-3",
                    style: "display: flex; flex-direction: column; gap: 0.55rem;",
                    span { class: "text-xs text-foreground-muted", "Live Component Preview" }
                    div { style: "display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem;",
                        span {
                            style: "padding: 0.35rem 0.75rem; border-radius: 0.45rem; background: {hex}; color: #ffffff; font-size: 0.75rem; font-weight: 600;",
                            "Deploy Release"
                        }
                        span {
                            style: "padding: 0.2rem 0.55rem; border-radius: 9999px; border: 1px solid {hex}; color: {hex}; font-size: 0.7rem; font-weight: 600;",
                            "Active Badge"
                        }
                    }
                }
            }
        }
    }
}
