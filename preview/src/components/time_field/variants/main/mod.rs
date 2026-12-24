use dioxus::prelude::*;
use dioxus_components::TimeField;
use dioxus_components::time_field::{TimeSegmentKind, TimeValue};

#[component]
pub fn Demo() -> Element {
    let mut time = use_signal(|| TimeValue::new(9, 30, 0));

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            TimeField::Root {
                value: time(),
                on_value_change: move |next| time.set(next),
                TimeField::Segment { kind: TimeSegmentKind::Hour }
                TimeField::Separator {}
                TimeField::Segment { kind: TimeSegmentKind::Minute }
                TimeField::Period {}
            }
            p {
                class: "m-0 h-5 font-mono text-xs tabular-nums text-foreground-muted",
                "data-time-demo-value": "{time().hour:02}:{time().minute:02}",
                "Selected: {time().hour:02}:{time().minute:02}"
            }
        }
    }
}
