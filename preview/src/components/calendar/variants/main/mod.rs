use dioxus::prelude::*;
use dioxus_components::calendar::Calendar;
use time::{macros::date, Date};

#[component]
pub fn Demo() -> Element {
    let mut selected_date = use_signal(|| None::<Date>);
    let mut view_date = use_signal(|| date!(2026 - 05 - 15));

    rsx! {
        div { class: "flex flex-col items-center gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex w-full items-center justify-between gap-2",
                span { class: "text-xs font-medium uppercase tracking-wider text-foreground-subtle",
                    "Schedule Date"
                }
                span { class: "rounded-full border border-border bg-surface px-2.5 py-0.5 text-xs font-medium text-foreground-muted",
                    if let Some(d) = selected_date() {
                        "{d}"
                    } else {
                        "No date selected"
                    }
                }
            }
            Calendar {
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
        }
    }
}
