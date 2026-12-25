use dioxus::prelude::*;
use dioxus_components::time_field::{TimeSegmentKind, TimeValue};
use dioxus_components::TimeField;

#[component]
pub fn Demo() -> Element {
    let mut time = use_signal(|| TimeValue::new(9, 30, 0));

    let t = time();
    let window_label = match t.hour {
        0..=5 => ("Off-Peak Window", "#10b981"),
        6..=17 => ("Business Hours", "#4f46e5"),
        _ => ("Evening Window", "#f59e0b"),
    };

    let pill_style = |active: bool| -> &'static str {
        if active {
            "padding: 0.25rem 0.6rem; border-radius: 0.5rem; border: 1px solid #4f46e5; background: #4f46e5; color: #ffffff; font-size: 0.72rem; font-weight: 600; cursor: pointer;"
        } else {
            "padding: 0.25rem 0.6rem; border-radius: 0.5rem; border: 1px solid var(--border, #334155); background: transparent; color: inherit; font-size: 0.72rem; font-weight: 500; cursor: pointer;"
        }
    };

    rsx! {
        div {
            class: "w-full rounded-xl border border-border bg-surface p-5",
            style: "max-width: 26rem; display: flex; flex-direction: column; gap: 1rem;",

            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem;",
                div { style: "display: flex; flex-direction: column; gap: 0.1rem;",
                    span { class: "text-sm font-semibold text-foreground", "Deployment Window" }
                    span { class: "text-xs text-foreground-subtle",
                        "Use ArrowUp / ArrowDown on segments or toggle AM/PM."
                    }
                }
                span {
                    style: "padding: 0.18rem 0.55rem; border-radius: 9999px; background: {window_label.1}; color: #ffffff; font-size: 0.68rem; font-weight: 600; white-space: nowrap;",
                    "{window_label.0}"
                }
            }

            // Preserves exact Playwright anchors: 2 spinbutton segments + [data-time-period]
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; flex-wrap: wrap;",
                TimeField::Root {
                    value: t,
                    on_value_change: move |next| time.set(next),
                    TimeField::Segment { kind: TimeSegmentKind::Hour }
                    TimeField::Separator {}
                    TimeField::Segment { kind: TimeSegmentKind::Minute }
                    TimeField::Period {}
                }
                p {
                    class: "m-0 font-mono text-xs tabular-nums text-foreground-muted",
                    "data-time-demo-value": "{t.hour:02}:{t.minute:02}",
                    "24h: {t.hour:02}:{t.minute:02}"
                }
            }

            div {
                class: "border-t border-border pt-3",
                style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                span { class: "text-xs text-foreground-subtle", "Quick presets:" }
                div { style: "display: flex; align-items: center; gap: 0.35rem;",
                    for (label, h, m) in [("09:30", 9u8, 30u8), ("14:00", 14u8, 0u8), ("21:15", 21u8, 15u8)] {
                        button {
                            r#type: "button",
                            style: pill_style(t.hour == h && t.minute == m),
                            onclick: move |_| time.set(TimeValue::new(h, m, 0)),
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}
