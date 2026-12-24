use dioxus::prelude::*;
use dioxus_components::time_field::{TimeSegmentKind, TimeValue};
use dioxus_components::TimeField;

#[component]
pub fn Demo() -> Element {
    let mut time_12 = use_signal(|| TimeValue::new(9, 30, 15));
    let mut time_24 = use_signal(|| TimeValue::new(14, 45, 0));
    let mut state_time = use_signal(|| TimeValue::new(17, 15, 30));

    let mut is_disabled = use_signal(|| false);
    let mut is_read_only = use_signal(|| false);
    let mut is_invalid = use_signal(|| false);

    let format_12 = |t: TimeValue| {
        let period = if t.is_pm() { "PM" } else { "AM" };
        format!("{:02}:{:02}:{:02} {}", t.hour_12(), t.minute, t.second, period)
    };

    let format_24 = |t: TimeValue| format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second);

    rsx! {
        div {
            id: "w3-time-field-root",
            class: "flex w-full max-w-lg flex-col gap-4 rounded-xl border border-border bg-surface-subtle p-5",

            div { class: "flex flex-col gap-2",
                div { class: "flex items-center justify-between gap-2",
                    span {
                        id: "w3-time-field-12h-label",
                        class: "text-sm font-semibold text-foreground",
                        "12-hour format with seconds"
                    }
                    span {
                        class: "text-xs font-medium tabular-nums text-foreground-muted",
                        "{format_12(time_12())}"
                    }
                }
                TimeField::Root {
                    aria_label: "12-hour shift start time".to_string(),
                    value: time_12(),
                    hour_cycle_24: false,
                    on_value_change: move |next| time_12.set(next),
                    TimeField::Segment { kind: TimeSegmentKind::Hour }
                    TimeField::Separator {}
                    TimeField::Segment { kind: TimeSegmentKind::Minute }
                    TimeField::Separator {}
                    TimeField::Segment { kind: TimeSegmentKind::Second }
                    TimeField::Period {}
                }
            }

            div { class: "flex flex-col gap-2 border-t border-border pt-3",
                div { class: "flex items-center justify-between gap-2",
                    span {
                        id: "w3-time-field-24h-label",
                        class: "text-sm font-semibold text-foreground",
                        "24-hour format with seconds"
                    }
                    span {
                        class: "text-xs font-medium tabular-nums text-foreground-muted",
                        "{format_24(time_24())}"
                    }
                }
                TimeField::Root {
                    aria_label: "24-hour deployment window".to_string(),
                    value: time_24(),
                    hour_cycle_24: true,
                    on_value_change: move |next| time_24.set(next),
                    TimeField::Segment { kind: TimeSegmentKind::Hour }
                    TimeField::Separator {}
                    TimeField::Segment { kind: TimeSegmentKind::Minute }
                    TimeField::Separator {}
                    TimeField::Segment { kind: TimeSegmentKind::Second }
                }
            }

            div { class: "flex flex-col gap-3 border-t border-border pt-3",
                div { class: "flex flex-wrap items-center justify-between gap-2",
                    span {
                        id: "w3-time-field-states-label",
                        class: "text-sm font-semibold text-foreground",
                        "Interactive states"
                    }
                    div { class: "flex flex-wrap gap-2",
                        button {
                            id: "w3-time-field-toggle-readonly",
                            r#type: "button",
                            aria_pressed: if is_read_only() { "true" } else { "false" },
                            class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                            style: if is_read_only() { "border-color: var(--primary-color-5);" } else { "" },
                            onclick: move |_| is_read_only.toggle(),
                            "Read-only"
                        }
                        button {
                            id: "w3-time-field-toggle-invalid",
                            r#type: "button",
                            aria_pressed: if is_invalid() { "true" } else { "false" },
                            class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                            style: if is_invalid() { "border-color: var(--contrast-error-color, #dc2626);" } else { "" },
                            onclick: move |_| is_invalid.toggle(),
                            "Invalid"
                        }
                        button {
                            id: "w3-time-field-toggle-disabled",
                            r#type: "button",
                            aria_pressed: if is_disabled() { "true" } else { "false" },
                            class: "rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-foreground hover:bg-surface-hover",
                            style: if is_disabled() { "border-color: var(--primary-color-5);" } else { "" },
                            onclick: move |_| is_disabled.toggle(),
                            "Disabled"
                        }
                    }
                }
                TimeField::Root {
                    aria_label: "State demo time field".to_string(),
                    value: state_time(),
                    hour_cycle_24: true,
                    read_only: is_read_only(),
                    invalid: is_invalid(),
                    disabled: is_disabled(),
                    on_value_change: move |next| state_time.set(next),
                    TimeField::Segment { kind: TimeSegmentKind::Hour }
                    TimeField::Separator {}
                    TimeField::Segment { kind: TimeSegmentKind::Minute }
                    TimeField::Separator {}
                    TimeField::Segment { kind: TimeSegmentKind::Second }
                }
                if is_invalid() {
                    p {
                        id: "w3-time-field-error-msg",
                        class: "m-0 text-xs font-medium",
                        style: "color: var(--contrast-error-color, #dc2626);",
                        "Cutoff time must be within business hours (08:00–18:00)."
                    }
                } else {
                    p {
                        class: "m-0 text-xs text-foreground-subtle",
                        "Use ArrowLeft/ArrowRight between segments, ArrowUp/ArrowDown or digits to edit."
                    }
                }
            }
        }
    }
}
