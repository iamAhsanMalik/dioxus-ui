use dioxus_components::time_field::{
    TimeField, TimeFieldPeriod, TimeFieldSegment, TimeFieldSeparator, TimeSegmentKind, TimeValue,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let mut time = use_signal(|| TimeValue::new(9, 30, 0));

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
            TimeField {
                value: time(),
                on_value_change: move |next| time.set(next),
                TimeFieldSegment { kind: TimeSegmentKind::Hour }
                TimeFieldSeparator {}
                TimeFieldSegment { kind: TimeSegmentKind::Minute }
                TimeFieldPeriod {}
            }
            p { "data-time-demo-value": "{time().hour:02}:{time().minute:02}", "Selected: {time().hour:02}:{time().minute:02}" }
        }
    }
}
