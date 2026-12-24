use dioxus::prelude::*;
use dioxus_components::Meter;

fn zone_label(value: f64, low: f64, high: f64, optimum: f64) -> (&'static str, &'static str) {
    if optimum < low {
        if value < low {
            ("Optimum", "text-foreground")
        } else if value <= high {
            ("Suboptimum", "text-foreground-muted")
        } else {
            ("Critical", "text-danger")
        }
    } else if optimum > high {
        if value > high {
            ("Optimum", "text-foreground")
        } else if value >= low {
            ("Suboptimum", "text-foreground-muted")
        } else {
            ("Critical", "text-danger")
        }
    } else if value >= low && value <= high {
        ("Optimum", "text-foreground")
    } else {
        ("Suboptimum", "text-foreground-muted")
    }
}

#[component]
pub fn Demo() -> Element {
    let mut reading = use_signal(|| 55.0f64);
    let current = reading();

    let (cpu_state, cpu_cls) = zone_label(current, 30.0, 75.0, 15.0);
    let (bat_state, bat_cls) = zone_label(current, 25.0, 75.0, 95.0);
    let (pool_state, pool_cls) = zone_label(current, 40.0, 70.0, 55.0);

    let current_int = current as u32;

    rsx! {
        div {
            id: "w3-meter-root",
            class: "w-full max-w-lg rounded-xl border border-border bg-surface p-5 shadow-sm",
            div { class: "mb-4 flex items-center justify-between gap-3",
                div {
                    h3 { class: "text-sm font-semibold text-foreground",
                        "Meter Thresholds & Optimum Zones"
                    }
                    p { class: "mt-0.5 text-xs text-foreground-muted",
                        "Compare low-is-good, high-is-good, and mid-range optimum thresholds."
                    }
                }
                span { class: "rounded-md border border-border bg-surface-subtle px-2 py-0.5 font-mono text-[11px] text-foreground-muted",
                    "{current_int}%"
                }
            }

            div { class: "mb-5 flex flex-col gap-2 rounded-lg border border-border bg-surface-subtle p-3",
                div { class: "flex items-center justify-between gap-2",
                    label {
                        r#for: "w3-meter-slider",
                        class: "text-xs font-medium text-foreground",
                        "Simulated reading"
                    }
                    div { class: "flex items-center gap-1",
                        for preset in [15.0f64, 55.0f64, 85.0f64] {
                            button {
                                r#type: "button",
                                class: if (current - preset).abs() < 0.5 { "rounded border border-border-strong bg-surface px-2 py-0.5 text-[11px] font-medium text-foreground" } else { "rounded border border-border bg-surface px-2 py-0.5 text-[11px] text-foreground-muted hover:text-foreground" },
                                onclick: move |_| reading.set(preset),
                                "{preset as u32}%"
                            }
                        }
                    }
                }
                input {
                    id: "w3-meter-slider",
                    r#type: "range",
                    min: "0",
                    max: "100",
                    step: "1",
                    value: "{current as i32}",
                    class: "w-full",
                    oninput: move |evt| {
                        if let Ok(v) = evt.value().parse::<f64>() {
                            reading.set(v);
                        }
                    },
                }
            }

            div { class: "flex flex-col gap-4",
                div { class: "flex flex-col gap-1.5",
                    div { class: "flex items-center justify-between text-[11px]",
                        span { class: "text-foreground-subtle", "low: 30 · high: 75 · optimum: 15" }
                        span { class: "font-medium {cpu_cls}", "{cpu_state}" }
                    }
                    Meter::Root {
                        value: current,
                        min: 0.0,
                        max: 100.0,
                        low: Some(30.0),
                        high: Some(75.0),
                        optimum: Some(15.0),
                        label_id: Some("w3-meter-cpu-label".to_string()),
                        aria_valuetext: Some(format!("{current_int} degrees celsius ({cpu_state})")),
                        Meter::Label { "CPU Temperature" }
                        Meter::Value {}
                        Meter::Track { Meter::Indicator {} }
                    }
                }

                div { class: "flex flex-col gap-1.5",
                    div { class: "flex items-center justify-between text-[11px]",
                        span { class: "text-foreground-subtle", "low: 25 · high: 75 · optimum: 95" }
                        span { class: "font-medium {bat_cls}", "{bat_state}" }
                    }
                    Meter::Root {
                        value: current,
                        min: 0.0,
                        max: 100.0,
                        low: Some(25.0),
                        high: Some(75.0),
                        optimum: Some(95.0),
                        label_id: Some("w3-meter-battery-label".to_string()),
                        aria_valuetext: Some(format!("{current_int} percent battery ({bat_state})")),
                        Meter::Label { "Battery Reserve" }
                        Meter::Value {}
                        Meter::Track { Meter::Indicator {} }
                    }
                }

                div { class: "flex flex-col gap-1.5",
                    div { class: "flex items-center justify-between text-[11px]",
                        span { class: "text-foreground-subtle", "low: 40 · high: 70 · optimum: 55" }
                        span { class: "font-medium {pool_cls}", "{pool_state}" }
                    }
                    Meter::Root {
                        value: current,
                        min: 0.0,
                        max: 100.0,
                        low: Some(40.0),
                        high: Some(70.0),
                        optimum: Some(55.0),
                        label_id: Some("w3-meter-pool-label".to_string()),
                        aria_valuetext: Some(format!("{current_int} percent pool load ({pool_state})")),
                        Meter::Label { "Worker Pool Target" }
                        Meter::Value {}
                        Meter::Track { Meter::Indicator {} }
                    }
                }
            }
        }
    }
}
