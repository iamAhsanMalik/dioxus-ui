use dioxus::prelude::*;
use dioxus_components::time_field::{
    TimeField, TimeFieldPeriod, TimeFieldSegment, TimeFieldSeparator, TimeSegmentKind, TimeValue,
};

#[component]
pub fn Demo() -> Element {
    let mut time = use_signal(|| TimeValue::new(9, 30, 0));

    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-semibold text-foreground", "Daily standup" }
                span { class: "text-xs text-foreground-subtle",
                    "Type digits or use Up/Down arrows on each segment."
                }
            }
            TimeField {
                value: time(),
                on_value_change: move |next| time.set(next),
                TimeFieldSegment { kind: TimeSegmentKind::Hour }
                TimeFieldSeparator {}
                TimeFieldSegment { kind: TimeSegmentKind::Minute }
                TimeFieldPeriod {}
            }
            p {
                class: "m-0 text-xs font-medium tabular-nums text-foreground-muted",
                "data-time-demo-value": "{time().hour:02}:{time().minute:02}",
                "Selected: {time().hour:02}:{time().minute:02}"
            }
        }
    }
}
