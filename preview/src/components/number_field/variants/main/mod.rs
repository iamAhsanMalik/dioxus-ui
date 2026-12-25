use dioxus::prelude::*;
use dioxus_components::number_field::{NumberFieldSize, NumberFieldVariant};
use dioxus_components::NumberField;

#[component]
pub fn Demo() -> Element {
    let mut seats = use_signal(|| 5.0_f64);
    let mut annual = use_signal(|| false);
    let mut variant = use_signal(|| NumberFieldVariant::Default);
    let mut size = use_signal(|| NumberFieldSize::Md);

    let per_seat = if annual() { 15 } else { 19 };
    let seat_count = seats().round().clamp(0.0, 10.0) as u32;
    let total = seat_count * per_seat;

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.25rem 0.6rem; border-radius: 9999px; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.7rem; font-weight: 600; cursor: pointer; white-space: nowrap;"
        } else {
            "padding: 0.25rem 0.6rem; border-radius: 9999px; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.7rem; font-weight: 500; cursor: pointer; white-space: nowrap;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 30rem; display: flex; flex-direction: column; gap: 1rem;",

            // Header + Billing Cycle Toggle
            div { style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Team Seats & Billing" }
                    span { class: "text-xs text-foreground-subtle",
                        "Clamped 0–10 seats. Supports +/- buttons, ArrowUp/Down, Home, and End."
                    }
                }
                div { style: "display: inline-flex; gap: 0.3rem;",
                    button {
                        r#type: "button",
                        style: pill_style(!annual()),
                        onclick: move |_| annual.set(false),
                        "Monthly"
                    }
                    button {
                        r#type: "button",
                        style: pill_style(annual()),
                        onclick: move |_| annual.set(true),
                        "Annual (-20%)"
                    }
                }
            }

            // Variant & Size controls
            div { style: "display: flex; flex-wrap: wrap; gap: 0.65rem; align-items: center;",
                div { style: "display: flex; align-items: center; gap: 0.25rem; flex-wrap: wrap;",
                    span { class: "text-xs text-foreground-muted", "Style:" }
                    for (label_text, target) in [
                        ("Default", NumberFieldVariant::Default),
                        ("Outline", NumberFieldVariant::Outline),
                        ("Filled", NumberFieldVariant::Filled),
                        ("Ghost", NumberFieldVariant::Ghost),
                    ] {
                        button {
                            r#type: "button",
                            style: pill_style(variant() == target),
                            onclick: move |_| variant.set(target),
                            "{label_text}"
                        }
                    }
                }
                div { style: "display: flex; align-items: center; gap: 0.25rem;",
                    span { class: "text-xs text-foreground-muted", "Size:" }
                    for (label_text, target) in [
                        ("Sm", NumberFieldSize::Sm),
                        ("Md", NumberFieldSize::Md),
                        ("Lg", NumberFieldSize::Lg),
                    ] {
                        button {
                            r#type: "button",
                            style: pill_style(size() == target),
                            onclick: move |_| size.set(target),
                            "{label_text}"
                        }
                    }
                }
            }

            // Core NumberField (preserves exact Playwright anchors: Quantity, Increase, Decrease, 5, 0..10)
            div {
                class: "rounded-lg border border-border bg-surface-subtle p-4",
                style: "display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 1rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.35rem;",
                    span { class: "text-xs font-semibold text-foreground", "Team seats" }
                    NumberField::Root {
                        value: Some(seats()),
                        default_value: Some(5.0),
                        min: Some(0.0),
                        max: Some(10.0),
                        step: 1.0,
                        variant: variant(),
                        size: size(),
                        on_value_change: move |next: Option<f64>| {
                            if let Some(v) = next {
                                seats.set(v);
                            }
                        },
                        NumberField::Group {
                            NumberField::Decrement { aria_label: "Decrease", "-" }
                            NumberField::Input { aria_label: "Quantity" }
                            NumberField::Increment { aria_label: "Increase", "+" }
                        }
                    }
                }
                div { style: "display: flex; flex-direction: column; align-items: flex-end; gap: 0.1rem; min-width: 7.5rem;",
                    span { class: "text-xs text-foreground-muted", "Estimated total" }
                    span { class: "font-mono text-lg font-semibold tabular-nums text-foreground",
                        "${total}/mo"
                    }
                    span { class: "font-mono text-xs tabular-nums text-foreground-subtle",
                        "{seat_count} × ${per_seat}/seat"
                    }
                }
            }
        }
    }
}
