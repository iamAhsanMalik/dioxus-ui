use dioxus::prelude::*;
use dioxus_components::DatePicker;
use dioxus_components::date_picker::DatePicker;
use time::Date;

#[component]
pub fn Demo() -> Element {
    let mut selected_date = use_signal(|| None::<Date>);

    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3 rounded-xl border border-border bg-surface-subtle p-5",
            div { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-semibold text-foreground", "Release date" }
                span { class: "text-xs text-foreground-subtle",
                    "Enter a date directly or open the calendar popover."
                }
            }
            DatePicker::Root {
                selected_date: selected_date(),
                on_value_change: move |v| {
                    selected_date.set(v);
                },
            }
            if let Some(d) = selected_date() {
                span { class: "text-xs text-foreground-muted", "Scheduled for {d}" }
            }
        }
    }
}
