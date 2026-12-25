use dioxus::prelude::*;
use dioxus_components::Calendar;
use time::{macros::date, Date};

#[component]
pub fn Demo() -> Element {
    let mut selected_date = use_signal(|| None::<Date>);
    let mut view_date = use_signal(|| date!(2026 - 05 - 15));

    let label = selected_date()
        .map(|d| format!("Selected: {d}"))
        .unwrap_or_else(|| "Select a date".to_string());

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            Calendar::Root {
                selected_date: selected_date(),
                on_date_change: move |date| {
                    selected_date.set(date);
                },
                view_date: view_date(),
                on_view_change: move |new_view: Date| {
                    view_date.set(new_view);
                },
                min_date: date!(1995 - 07 - 21),
                max_date: date!(2035 - 09 - 11),
            }
            p { class: "m-0 h-5 font-mono text-xs tabular-nums text-foreground-muted",
                "{label}"
            }
        }
    }
}
